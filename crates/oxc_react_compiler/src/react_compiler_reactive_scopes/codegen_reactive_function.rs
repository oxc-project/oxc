// Copyright (c) Meta Platforms, Inc. and affiliates.
//
// This source code is licensed under the MIT license found in the
// LICENSE file in the root directory of this source tree.

//! Code generation pass: converts a `ReactiveFunction` tree back into a Babel-compatible
//! AST with memoization (the memo-cache import) wired in.
//!
//! This is the final pass in the compilation pipeline.
//!
//! Corresponds to `src/ReactiveScopes/CodegenReactiveFunction.ts` in the TS compiler.

use std::borrow::Cow;
use std::fmt::Write as _;

use oxc_str::{Ident, IdentHashMap, IdentHashSet, format_ident};
use rustc_hash::FxHashMap;
use rustc_hash::FxHashSet;
use smallvec::SmallVec;

use crate::diagnostics;
use crate::options::PluginOptions;
use crate::react_compiler_hir::ArrayElement;
use crate::react_compiler_hir::ArrayPattern;
use crate::react_compiler_hir::BlockId;
use crate::react_compiler_hir::DeclarationId;
use crate::react_compiler_hir::FunctionExpressionType;
use crate::react_compiler_hir::FunctionId;
use crate::react_compiler_hir::IdentifierId;
use crate::react_compiler_hir::InstructionKind;
use crate::react_compiler_hir::InstructionValue;
use crate::react_compiler_hir::JsxAttribute;
use crate::react_compiler_hir::JsxTag;
use crate::react_compiler_hir::ObjectPattern;
use crate::react_compiler_hir::ObjectPropertyKey;
use crate::react_compiler_hir::ObjectPropertyOrSpread;
use crate::react_compiler_hir::ObjectPropertyType;
use crate::react_compiler_hir::ParamPattern;
use crate::react_compiler_hir::Pattern;
use crate::react_compiler_hir::Place;
use crate::react_compiler_hir::PlaceOrSpread;
use crate::react_compiler_hir::PrimitiveValue;
use crate::react_compiler_hir::PropertyLiteral;
use crate::react_compiler_hir::ScopeId;
use crate::react_compiler_hir::TypeCast;
use crate::react_compiler_hir::environment::{Environment, OutputMode};
use crate::react_compiler_hir::reactive::PrunedReactiveScopeBlock;
use crate::react_compiler_hir::reactive::ReactiveBlock;
use crate::react_compiler_hir::reactive::ReactiveFunction;
use crate::react_compiler_hir::reactive::ReactiveInstruction;
use crate::react_compiler_hir::reactive::ReactiveScopeBlock;
use crate::react_compiler_hir::reactive::ReactiveStatement;
use crate::react_compiler_hir::reactive::ReactiveTerminal;
use crate::react_compiler_hir::reactive::ReactiveTerminalTargetKind;
use crate::react_compiler_hir::reactive::ReactiveValue;
use crate::scope::ScopeResolver;
use oxc_diagnostics::OxcDiagnostic;
use oxc_span::{GetSpan, GetSpanMut, Span};

use crate::react_compiler_reactive_scopes::build_reactive_function::build_reactive_function;
use crate::react_compiler_reactive_scopes::outline_captured_closures::{
    ClosureOutlinePlan, is_static_outlineable_method_key, plan_captured_closure_outlining,
};
use crate::react_compiler_reactive_scopes::prune_hoisted_contexts::prune_hoisted_contexts;
use crate::react_compiler_reactive_scopes::prune_unused_labels::prune_unused_labels;
use crate::react_compiler_reactive_scopes::prune_unused_lvalues::prune_unused_lvalues;
use crate::react_compiler_reactive_scopes::rename_variables::rename_variables;

// =============================================================================
// Public API
// =============================================================================

const MEMO_CACHE_SENTINEL: &str = "react.memo_cache_sentinel";
pub const EARLY_RETURN_SENTINEL: &str = "react.early_return_sentinel";

/// FBT tags whose children get special codegen treatment.
const SINGLE_CHILD_FBT_TAGS: &[&str] = &["fbt:param", "fbs:param"];

/// Top-level entry point: produces an oxc-shaped
/// [`crate::react_compiler::entrypoint::compile_result::CodegenFunction`] from a
/// reactive function, building oxc AST directly via [`oxc_ast::builder::AstBuilder`].
pub fn codegen_function<'a: 'ir, 'ir>(
    ast: &oxc_ast::builder::AstBuilder<'a>,
    func: &ReactiveFunction<'ir>,
    env: &mut Environment<'ir>,
    scope: &ScopeResolver<'_>,
    unique_identifiers: IdentHashSet<'ir>,
    fbt_operands: FxHashSet<IdentifierId>,
    opts: &PluginOptions,
) -> Result<crate::react_compiler::entrypoint::compile_result::CodegenFunction<'a>, OxcDiagnostic> {
    codegen_function_impl(ast, func, env, scope, unique_identifiers, &fbt_operands, opts)
}

fn codegen_function_impl<'a: 'ir, 'ir>(
    ast: &oxc_ast::builder::AstBuilder<'a>,
    func: &ReactiveFunction<'ir>,
    env: &mut Environment<'ir>,
    scope: &ScopeResolver<'_>,
    unique_identifiers: IdentHashSet<'ir>,
    fbt_operands: &FxHashSet<IdentifierId>,
    opts: &PluginOptions,
) -> Result<crate::react_compiler::entrypoint::compile_result::CodegenFunction<'a>, OxcDiagnostic> {
    use crate::react_compiler::entrypoint::compile_result::CodegenFunction as OxcCodegenFunction;
    use oxc_span::SPAN;

    // Unlike the TS implementation, plan outlining for closures whose V8
    // shared function `Context` would retain bindings from other reactive scopes.
    let closure_outline_plan = if env.has_errors() {
        ClosureOutlinePlan::default()
    } else {
        plan_captured_closure_outlining(func, env, fbt_operands, opts)?
    };

    let mut temp_def_uses = vec![0u8; env.identifiers.len()];
    count_codegen_temp_def_uses(func, env, &mut temp_def_uses);

    let mut cx = OxcContext::new(
        oxc_ast::builder::AstBuilder::from_counter(ast.allocator(), ast.counter()),
        env,
        scope,
        unique_identifiers,
        fbt_operands,
        closure_outline_plan,
        temp_def_uses,
    );

    let mut compiled = ox_codegen_reactive_function(&mut cx, func)?;

    // enableEmitHookGuards: wrap the compiled body in push/pop dispatcher guards.
    // Runs before the memo-cache preface is unshifted so `const $ = _c(n)` stays
    // outside the guard, matching TS `codegenFunction`.
    if cx.env.output_mode == OutputMode::Client
        && let Some(guard_name) = cx.env.hook_guard_name.as_deref()
    {
        let body_stmts =
            std::mem::replace(&mut compiled.body.statements, oxc_allocator::ArenaVec::new_in(ast));
        let guarded = ox_create_hook_guard(
            &cx.ast,
            guard_name,
            body_stmts,
            GuardKind::PushHookGuard,
            GuardKind::PopHookGuard,
        );
        compiled.body.statements = oxc_allocator::ArenaVec::from_value_in(guarded, ast);
    }

    let cache_count = compiled.memo_slots_used;
    if cache_count != 0 {
        let cache_name = cx.synthesize_name("$");
        let memo_cache_name =
            cx.env.memo_cache_name.expect("memo cache name reserved in compile_program");
        // const $ = _c(N)
        let use_memo_cache = oxc_ast::ast::Expression::new_call_expression(
            SPAN,
            oxc_ast::ast::Expression::new_identifier(
                SPAN,
                ox_str(ast, memo_cache_name.as_str()),
                ast,
            ),
            None,
            [oxc_ast::ast::Argument::from(ox_number(ast, cache_count as f64, SPAN))],
            false,
            ast,
        );
        let declarator = oxc_ast::ast::VariableDeclarator::new(
            SPAN,
            oxc_ast::ast::BindingPattern::new_binding_identifier(
                SPAN,
                ox_str(ast, &cache_name),
                ast,
            ),
            None,
            Some(use_memo_cache),
            false,
            ast,
        );
        let preface =
            oxc_ast::ast::Statement::VariableDeclaration(oxc_ast::ast::VariableDeclaration::boxed(
                SPAN,
                oxc_ast::ast::VariableDeclarationKind::Const,
                [declarator],
                false,
                ast,
            ));
        let body_stmts =
            std::mem::replace(&mut compiled.body.statements, oxc_allocator::ArenaVec::new_in(ast));
        let mut new_body = oxc_allocator::ArenaVec::with_capacity_in(body_stmts.len() + 1, ast);
        new_body.push(preface);
        new_body.extend(body_stmts);
        compiled.body.statements = new_body;
    }

    let id = func.id.map(|name| {
        oxc_ast::ast::BindingIdentifier::new(
            func.id_span.or(func.span).unwrap_or_default(),
            ox_str(ast, name.as_str()),
            ast,
        )
    });

    // Release the borrow of `env` held by `cx` so the outlined functions can be
    // compiled with fresh contexts (mirrors TS `codegenFunction`).
    let outlined_closures = std::mem::take(&mut cx.outlined_closures);
    drop(cx);

    let mut outlined = ox_codegen_outlined(ast, env, scope, fbt_operands, opts)?;
    outlined.extend(outlined_closures);

    Ok(OxcCodegenFunction {
        span: func.span,
        id,
        params: compiled.params,
        body: compiled.body,
        generator: func.generator,
        is_async: func.is_async,
        memo_slots_used: compiled.memo_slots_used,
        outlined,
    })
}

/// Compile the functions accumulated during the outlining passes (stored on the
/// `Environment`) into `CodegenFunction`s. Mirrors the `outlined` loop in TS
/// `codegenFunction`: for each entry build its reactive function, run the same
/// prune passes + variable renaming, then codegen it with a fresh context.
fn ox_codegen_outlined<'a: 'ir, 'ir>(
    ast: &oxc_ast::builder::AstBuilder<'a>,
    env: &mut Environment<'ir>,
    scope: &ScopeResolver<'_>,
    fbt_operands: &FxHashSet<IdentifierId>,
    opts: &PluginOptions,
) -> Result<
    Vec<crate::react_compiler::entrypoint::compile_result::OutlinedFunction<'a>>,
    OxcDiagnostic,
> {
    use crate::react_compiler::entrypoint::compile_result::OutlinedFunction as OxcOutlinedFunction;

    let entries = env.take_outlined_functions();
    let mut outlined = Vec::with_capacity(entries.len());
    for entry in entries {
        let mut reactive_function = build_reactive_function(&entry.func, env)?;
        prune_unused_labels(&mut reactive_function, env)?;
        prune_unused_lvalues(&mut reactive_function, env);
        prune_hoisted_contexts(&mut reactive_function, env)?;

        let identifiers = rename_variables(&mut reactive_function, env);

        let func = codegen_function_impl(
            ast,
            &reactive_function,
            env,
            scope,
            identifiers,
            fbt_operands,
            opts,
        )?;
        outlined.push(OxcOutlinedFunction { func, fn_type: entry.fn_type });
    }
    Ok(outlined)
}

// =============================================================================
// oxc codegen orchestration
//
// Walks the reactive function tree and builds oxc nodes via `AstBuilder`. The
// HIR-driven control flow mirrors the TS compiler's `CodegenReactiveFunction`.
// =============================================================================

use oxc_allocator::GetAllocator;
use oxc_allocator::IntoIn;
use oxc_ast::ast as oxc;
use oxc_span::SPAN;

// Temp value tracking. Maps a temporary's declaration to its emitted oxc value.
// Single-def, single-use unnamed temporaries are stored as `Owned` and moved
// out in O(1) on read (avoiding O(N^2) `clone_in` on nested JSX/expression
// trees); multi-use or re-assigned temporaries are scratch-arena-allocated as
// `Shared` and cloned into the AST arena on read. Scoped resets use an undo-log
// (`temp_trail`) instead of cloning the map.
enum TempEntry<'a, 'ir> {
    /// Parameter, self-binding, catch binding, or unnamed destructure binding
    /// with no inlinable value.
    Declared,
    /// Single-def, single-use temporary moved out on its sole read.
    Owned(Option<OxValue<'a>>),
    /// Potentially multi-use temporary allocated in the scratch arena and cloned on read.
    Shared(&'ir OxValue<'a>),
}

impl TempEntry<'_, '_> {
    #[inline]
    fn has_value(&self) -> bool {
        !matches!(self, Self::Declared)
    }
}

type OxcTemporaries<'a, 'ir> = FxHashMap<DeclarationId, TempEntry<'a, 'ir>>;

const TEMP_DEF_MASK: u8 = 0b0000_0011;
const TEMP_USE_SHIFT: u8 = 2;
const TEMP_USE_MASK: u8 = 0b0000_1100;
const TEMP_SINGLE_DEF_ZERO_USE: u8 = 1;
const TEMP_SINGLE_DEF_ONE_USE: u8 = 1 | (1 << TEMP_USE_SHIFT);

#[inline]
fn record_temp_def(counts: &mut Vec<u8>, decl_id: DeclarationId) {
    let idx = decl_id.index();
    if idx >= counts.len() {
        counts.resize(idx + 1, 0);
    }
    let slot = &mut counts[idx];
    let defs = *slot & TEMP_DEF_MASK;
    if defs < 2 {
        *slot = (*slot & !TEMP_DEF_MASK) | (defs + 1);
    }
}

#[inline]
fn record_temp_use(counts: &mut Vec<u8>, decl_id: DeclarationId) {
    let idx = decl_id.index();
    if idx >= counts.len() {
        counts.resize(idx + 1, 0);
    }
    let slot = &mut counts[idx];
    let uses = (*slot & TEMP_USE_MASK) >> TEMP_USE_SHIFT;
    if uses < 2 {
        *slot = (*slot & !TEMP_USE_MASK) | ((uses + 1) << TEMP_USE_SHIFT);
    }
}

#[inline]
fn mark_outer_temp_multi_use(counts: &mut [u8], decl_id: DeclarationId) {
    let idx = decl_id.index();
    if let Some(slot) = counts.get_mut(idx)
        && (*slot & TEMP_DEF_MASK) != 0
    {
        *slot = (*slot & !TEMP_USE_MASK) | (2 << TEMP_USE_SHIFT);
    }
}

/// Count codegen definitions and emitted reads per `DeclarationId` so single-def,
/// single-use temporaries can be moved directly out of `cx.temp` instead of cloned.
/// Any declaration defined in `func` and also referenced by a nested `HirFunction`
/// is marked multi-use so inner functions never consume an outer `Owned` entry.
fn count_codegen_temp_def_uses(
    func: &ReactiveFunction<'_>,
    env: &Environment<'_>,
    counts: &mut Vec<u8>,
) {
    let mut nested_fns: SmallVec<[FunctionId; 4]> = SmallVec::new();

    if let Some(place) = &func.self_binding {
        record_temp_def(counts, env.identifiers[place.identifier].declaration_id);
    }
    for param in &func.params {
        let place = match param {
            ParamPattern::Place(p) => p,
            ParamPattern::Spread(sp) => &sp.place,
        };
        record_temp_def(counts, env.identifiers[place.identifier].declaration_id);
    }
    count_reactive_block(&func.body, env, counts, &mut nested_fns);

    // Step 2: conservatively mark any temp defined in `func` that is referenced
    // anywhere inside a nested `HirFunction` as multi-use (`Shared`).
    while let Some(fn_id) = nested_fns.pop() {
        let hir = &env.functions[fn_id];
        for place in &hir.context {
            mark_outer_temp_multi_use(counts, env.identifiers[place.identifier].declaration_id);
        }
        for block in hir.body.blocks.values() {
            for phi in &block.phis {
                mark_outer_temp_multi_use(
                    counts,
                    env.identifiers[phi.place.identifier].declaration_id,
                );
                for op in phi.operands.values() {
                    mark_outer_temp_multi_use(
                        counts,
                        env.identifiers[op.identifier].declaration_id,
                    );
                }
            }
            for &instr_id in &block.instructions {
                let instr = &hir.instructions[instr_id.index()];
                for_each_codegen_instruction_value_operand(
                    &instr.value,
                    &mut |place| {
                        mark_outer_temp_multi_use(
                            counts,
                            env.identifiers[place.identifier].declaration_id,
                        );
                    },
                    &mut |nested_id| nested_fns.push(nested_id),
                );
            }
            for_each_hir_terminal_operand(&block.terminal, &mut |place| {
                mark_outer_temp_multi_use(counts, env.identifiers[place.identifier].declaration_id);
            });
        }
    }
}

fn count_reactive_block(
    block: &ReactiveBlock<'_>,
    env: &Environment<'_>,
    counts: &mut Vec<u8>,
    nested_fns: &mut SmallVec<[FunctionId; 4]>,
) {
    for stmt in block {
        match stmt {
            ReactiveStatement::Instruction(instr) => {
                count_reactive_instruction(instr, env, counts, nested_fns);
            }
            ReactiveStatement::Scope(ReactiveScopeBlock { instructions, .. })
            | ReactiveStatement::PrunedScope(PrunedReactiveScopeBlock { instructions, .. }) => {
                count_reactive_block(instructions, env, counts, nested_fns);
            }
            ReactiveStatement::Terminal(term_stmt) => {
                count_reactive_terminal(&term_stmt.terminal, env, counts, nested_fns);
            }
        }
    }
}

fn count_reactive_instruction(
    instr: &ReactiveInstruction<'_>,
    env: &Environment<'_>,
    counts: &mut Vec<u8>,
    nested_fns: &mut SmallVec<[FunctionId; 4]>,
) {
    if let Some(lvalue) = &instr.lvalue {
        record_temp_def(counts, env.identifiers[lvalue.identifier].declaration_id);
    }
    if let ReactiveValue::Instruction(iv) = &instr.value {
        match iv {
            InstructionValue::LoadContext { is_compound_assignment_result: true, .. }
                if instr.lvalue.is_none() =>
            {
                return;
            }
            InstructionValue::StartMemoize { .. } | InstructionValue::FinishMemoize { .. } => {
                return;
            }
            InstructionValue::Destructure { lvalue, .. }
                if lvalue.kind != InstructionKind::Reassign =>
            {
                for place in
                    crate::react_compiler_hir::visitors::each_pattern_operand(&lvalue.pattern)
                {
                    let ident = &env.identifiers[place.identifier];
                    if ident.name.is_none() {
                        record_temp_def(counts, ident.declaration_id);
                    }
                }
            }
            _ => {}
        }
    }
    count_reactive_value(&instr.value, env, counts, nested_fns);
}

fn count_reactive_value(
    value: &ReactiveValue<'_>,
    env: &Environment<'_>,
    counts: &mut Vec<u8>,
    nested_fns: &mut SmallVec<[FunctionId; 4]>,
) {
    match value {
        ReactiveValue::Instruction(iv) => {
            for_each_codegen_instruction_value_operand(
                iv,
                &mut |place| {
                    record_temp_use(counts, env.identifiers[place.identifier].declaration_id);
                },
                &mut |fn_id| nested_fns.push(fn_id),
            );
        }
        ReactiveValue::LogicalExpression { left, right, .. } => {
            count_reactive_value(left, env, counts, nested_fns);
            count_reactive_value(right, env, counts, nested_fns);
        }
        ReactiveValue::ConditionalExpression { test, consequent, alternate, .. } => {
            count_reactive_value(test, env, counts, nested_fns);
            count_reactive_value(consequent, env, counts, nested_fns);
            count_reactive_value(alternate, env, counts, nested_fns);
        }
        ReactiveValue::SequenceExpression { instructions, value, .. } => {
            for instr in instructions {
                count_reactive_instruction(instr, env, counts, nested_fns);
            }
            count_reactive_value(value, env, counts, nested_fns);
        }
        ReactiveValue::OptionalExpression { value, .. } => {
            count_reactive_value(value, env, counts, nested_fns);
        }
    }
}

fn count_reactive_terminal(
    terminal: &ReactiveTerminal<'_>,
    env: &Environment<'_>,
    counts: &mut Vec<u8>,
    nested_fns: &mut SmallVec<[FunctionId; 4]>,
) {
    match terminal {
        ReactiveTerminal::Break { .. } | ReactiveTerminal::Continue { .. } => {}
        ReactiveTerminal::Return { value, .. } | ReactiveTerminal::Throw { value, .. } => {
            record_temp_use(counts, env.identifiers[value.identifier].declaration_id);
        }
        ReactiveTerminal::If { test, consequent, alternate, .. } => {
            record_temp_use(counts, env.identifiers[test.identifier].declaration_id);
            count_reactive_block(consequent, env, counts, nested_fns);
            if let Some(alt) = alternate {
                count_reactive_block(alt, env, counts, nested_fns);
            }
        }
        ReactiveTerminal::Switch { test, cases, .. } => {
            record_temp_use(counts, env.identifiers[test.identifier].declaration_id);
            for case in cases {
                if let Some(case_test) = &case.test {
                    record_temp_use(counts, env.identifiers[case_test.identifier].declaration_id);
                }
                if let Some(block) = &case.block {
                    count_reactive_block(block, env, counts, nested_fns);
                }
            }
        }
        ReactiveTerminal::DoWhile { loop_block, test, .. }
        | ReactiveTerminal::While { test, loop_block, .. } => {
            count_reactive_value(test, env, counts, nested_fns);
            count_reactive_block(loop_block, env, counts, nested_fns);
        }
        ReactiveTerminal::For { init, test, update, loop_block, .. } => {
            count_reactive_value(init, env, counts, nested_fns);
            count_reactive_value(test, env, counts, nested_fns);
            if let Some(u) = update {
                count_reactive_value(u, env, counts, nested_fns);
            }
            count_reactive_block(loop_block, env, counts, nested_fns);
        }
        ReactiveTerminal::ForIn { init, loop_block, .. } => {
            count_reactive_value(init, env, counts, nested_fns);
            count_reactive_block(loop_block, env, counts, nested_fns);
        }
        ReactiveTerminal::ForOf { init, test, loop_block, .. } => {
            count_reactive_value(init, env, counts, nested_fns);
            count_reactive_value(test, env, counts, nested_fns);
            count_reactive_block(loop_block, env, counts, nested_fns);
        }
        ReactiveTerminal::Label { block, .. } => {
            count_reactive_block(block, env, counts, nested_fns);
        }
        ReactiveTerminal::Try { block, handler_binding, handler, .. } => {
            if let Some(binding) = handler_binding {
                record_temp_def(counts, env.identifiers[binding.identifier].declaration_id);
            }
            count_reactive_block(block, env, counts, nested_fns);
            count_reactive_block(handler, env, counts, nested_fns);
        }
    }
}

/// Visit every `Place` that `ox_codegen_place` may read when emitting `iv`,
/// excluding non-emitted operands (`MethodCall.receiver`, `IteratorNext.collection`,
/// update `value`, `ObjectPropertyType::Method.place`, `FinishMemoize.decl`).
fn for_each_codegen_instruction_value_operand(
    iv: &InstructionValue<'_>,
    on_place: &mut impl FnMut(Place),
    on_nested_fn: &mut impl FnMut(FunctionId),
) {
    match iv {
        InstructionValue::LoadLocal { place, .. } | InstructionValue::LoadContext { place, .. } => {
            on_place(*place);
        }
        InstructionValue::StoreLocal { value, .. }
        | InstructionValue::StoreContext { value, .. }
        | InstructionValue::StoreGlobal { value, .. }
        | InstructionValue::UnaryExpression { value, .. }
        | InstructionValue::TypeCastExpression { value, .. }
        | InstructionValue::Await { value, .. }
        | InstructionValue::NextPropertyOf { value, .. } => {
            on_place(*value);
        }
        InstructionValue::Destructure { lvalue, value, .. } => {
            on_place(*value);
            if let Pattern::Object(obj) = &lvalue.pattern {
                for prop in &obj.properties {
                    if let ObjectPropertyOrSpread::Property(p) = prop
                        && let ObjectPropertyKey::Computed { name, .. } = &p.key
                    {
                        on_place(*name);
                    }
                }
            }
        }
        InstructionValue::BinaryExpression { left, right, .. } => {
            on_place(*left);
            on_place(*right);
        }
        InstructionValue::CallExpression { callee, args, .. }
        | InstructionValue::NewExpression { callee, args, .. } => {
            on_place(*callee);
            for arg in args {
                match arg {
                    PlaceOrSpread::Place(p) => on_place(*p),
                    PlaceOrSpread::Spread(s) => on_place(s.place),
                }
            }
        }
        InstructionValue::MethodCall { property, args, .. } => {
            // `receiver` is not emitted by codegen (it is already embedded in `property`).
            on_place(*property);
            for arg in args {
                match arg {
                    PlaceOrSpread::Place(p) => on_place(*p),
                    PlaceOrSpread::Spread(s) => on_place(s.place),
                }
            }
        }
        InstructionValue::JsxExpression { tag, props, children, .. } => {
            if let JsxTag::Place(p) = tag {
                on_place(*p);
            }
            for attr in props {
                match attr {
                    JsxAttribute::Attribute { place, .. } => on_place(*place),
                    JsxAttribute::SpreadAttribute { argument, .. } => on_place(*argument),
                }
            }
            if let Some(children) = children {
                for child in children {
                    on_place(*child);
                }
            }
        }
        InstructionValue::JsxFragment { children, .. } => {
            for child in children {
                on_place(*child);
            }
        }
        InstructionValue::ObjectExpression { properties, .. } => {
            for prop in properties {
                match prop {
                    ObjectPropertyOrSpread::Property(obj_prop) => {
                        if let ObjectPropertyKey::Computed { name, .. } = &obj_prop.key {
                            on_place(*name);
                        }
                        if obj_prop.property_type == ObjectPropertyType::Property {
                            on_place(obj_prop.place);
                        }
                    }
                    ObjectPropertyOrSpread::Spread(s) => on_place(s.place),
                }
            }
        }
        InstructionValue::ArrayExpression { elements, .. } => {
            for elem in elements {
                match elem {
                    ArrayElement::Place(p) => on_place(*p),
                    ArrayElement::Spread(s) => on_place(s.place),
                    ArrayElement::Hole => {}
                }
            }
        }
        InstructionValue::PropertyLoad { object, .. }
        | InstructionValue::PropertyDelete { object, .. } => {
            on_place(*object);
        }
        InstructionValue::PropertyStore { object, value, .. } => {
            on_place(*object);
            on_place(*value);
        }
        InstructionValue::ComputedLoad { object, property, .. }
        | InstructionValue::ComputedDelete { object, property, .. } => {
            on_place(*object);
            on_place(*property);
        }
        InstructionValue::ComputedStore { object, property, value, .. } => {
            on_place(*object);
            on_place(*property);
            on_place(*value);
        }
        InstructionValue::TaggedTemplateExpression { tag, subexprs, .. } => {
            on_place(*tag);
            for p in subexprs {
                on_place(*p);
            }
        }
        InstructionValue::TemplateLiteral { subexprs, .. } => {
            for p in subexprs {
                on_place(*p);
            }
        }
        InstructionValue::GetIterator { collection, .. } => {
            on_place(*collection);
        }
        InstructionValue::IteratorNext { iterator, .. } => {
            on_place(*iterator);
        }
        InstructionValue::PrefixUpdateLocal { lvalue, .. }
        | InstructionValue::PrefixUpdateContext { lvalue, .. }
        | InstructionValue::PostfixUpdateLocal { lvalue, .. }
        | InstructionValue::PostfixUpdateContext { lvalue, .. } => {
            on_place(*lvalue);
        }
        InstructionValue::FunctionExpression { lowered_func, .. }
        | InstructionValue::ObjectMethod { lowered_func, .. } => {
            on_nested_fn(lowered_func.func);
        }
        InstructionValue::DeclareLocal { .. }
        | InstructionValue::DeclareContext { .. }
        | InstructionValue::Primitive { .. }
        | InstructionValue::JSXText { .. }
        | InstructionValue::RegExpLiteral { .. }
        | InstructionValue::MetaProperty { .. }
        | InstructionValue::LoadGlobal { .. }
        | InstructionValue::Debugger { .. }
        | InstructionValue::TSEnumDeclaration { .. }
        | InstructionValue::StartMemoize { .. }
        | InstructionValue::FinishMemoize { .. } => {}
    }
}

fn for_each_hir_terminal_operand(
    terminal: &crate::react_compiler_hir::Terminal<'_>,
    on_place: &mut impl FnMut(Place),
) {
    use crate::react_compiler_hir::Terminal;
    match terminal {
        Terminal::If { test, .. } | Terminal::Branch { test, .. } => on_place(*test),
        Terminal::Switch { test, cases, .. } => {
            on_place(*test);
            for case in cases {
                if let Some(case_test) = &case.test {
                    on_place(*case_test);
                }
            }
        }
        Terminal::Return { value, .. } | Terminal::Throw { value, .. } => on_place(*value),
        Terminal::Try { handler_binding: Some(binding), .. } => on_place(*binding),
        _ => {}
    }
}

use oxc_allocator::CloneIn;

/// oxc analog of the Babel `ExpressionOrJsxText`: an instruction value is usually an
/// expression, but JSX children codegen can produce raw `JSXText`, which is not an
/// `Expression` in oxc.
enum OxValue<'a> {
    Expression(oxc::Expression<'a>),
    JsxText(oxc_allocator::Box<'a, oxc::JSXText<'a>>),
}

fn ox_apply_span_to_value(value: &mut OxValue<'_>, span: Option<Span>) {
    let Some(span) = span else { return };
    match value {
        OxValue::Expression(expr) => *expr.span_mut() = span,
        OxValue::JsxText(text) => text.span = span,
    }
}

fn ox_statements_span(statements: &[oxc::Statement<'_>]) -> Option<Span> {
    statements.iter().map(GetSpan::span).filter(|span| !span.is_empty()).reduce(Span::merge)
}

impl<'a> OxValue<'a> {
    fn clone_in_with_semantic_ids(&self, allocator: &'a oxc_allocator::Allocator) -> OxValue<'a> {
        match self {
            OxValue::Expression(e) => OxValue::Expression(e.clone_in_with_semantic_ids(allocator)),
            OxValue::JsxText(t) => OxValue::JsxText(t.clone_in_with_semantic_ids(allocator)),
        }
    }
}

struct OxcContext<'a, 'ir, 'env> {
    ast: oxc_ast::builder::AstBuilder<'a>,
    env: &'env mut Environment<'ir>,
    scope: &'env ScopeResolver<'env>,
    next_cache_index: u32,
    declarations: FxHashSet<DeclarationId>,
    /// Bindings hoisted out of value blocks for a function-top `let` declaration.
    hoisted: Vec<Ident<'ir>>,
    /// Remaps hoisted value-block `DeclarationId`s to their fresh function-scoped names.
    hoisted_names: FxHashMap<DeclarationId, Ident<'ir>>,
    /// Next candidate suffix for `fresh_temp_name(false)` (`tN`).
    next_temp_index: u32,
    /// Next candidate suffix for `fresh_temp_name(true)` (`TN`).
    next_jsx_temp_index: u32,
    temp: OxcTemporaries<'a, 'ir>,
    /// Undo log for `temp`, replacing per-block/per-scope/per-closure `cx.temp.clone()`.
    temp_trail: Vec<(DeclarationId, Option<TempEntry<'a, 'ir>>)>,
    /// Packed 2-bit def/use counts per `DeclarationId` for `TempEntry::Owned` eligibility.
    temp_def_uses: Vec<u8>,
    object_methods: FxHashMap<IdentifierId, FunctionId>,
    unique_identifiers: IdentHashSet<'ir>,
    fbt_operands: &'env FxHashSet<IdentifierId>,
    synthesized_names: IdentHashMap<'ir, Ident<'ir>>,
    closure_outline_plan: ClosureOutlinePlan,
    outlined_closures: Vec<crate::react_compiler::entrypoint::compile_result::OutlinedFunction<'a>>,
}

impl<'a, 'ir, 'env> OxcContext<'a, 'ir, 'env> {
    fn new(
        ast: oxc_ast::builder::AstBuilder<'a>,
        env: &'env mut Environment<'ir>,
        scope: &'env ScopeResolver<'env>,
        unique_identifiers: IdentHashSet<'ir>,
        fbt_operands: &'env FxHashSet<IdentifierId>,
        closure_outline_plan: ClosureOutlinePlan,
        temp_def_uses: Vec<u8>,
    ) -> Self {
        OxcContext {
            ast,
            env,
            scope,
            next_cache_index: 0,
            declarations: FxHashSet::default(),
            hoisted: Vec::default(),
            hoisted_names: FxHashMap::default(),
            next_temp_index: 0,
            next_jsx_temp_index: 0,
            temp: FxHashMap::default(),
            temp_trail: Vec::new(),
            temp_def_uses,
            object_methods: FxHashMap::default(),
            unique_identifiers,
            fbt_operands,
            synthesized_names: IdentHashMap::default(),
            closure_outline_plan,
            outlined_closures: Vec::new(),
        }
    }

    #[inline]
    fn temp_mark(&self) -> usize {
        self.temp_trail.len()
    }

    #[inline]
    fn set_temp(&mut self, decl_id: DeclarationId, entry: TempEntry<'a, 'ir>) {
        let prev = self.temp.insert(decl_id, entry);
        self.temp_trail.push((decl_id, prev));
    }

    #[inline]
    fn set_temp_value(&mut self, decl_id: DeclarationId, value: OxValue<'a>) {
        let is_single_use = matches!(
            self.temp_def_uses.get(decl_id.index()).copied(),
            Some(TEMP_SINGLE_DEF_ZERO_USE | TEMP_SINGLE_DEF_ONE_USE)
        );
        let entry = if is_single_use {
            TempEntry::Owned(Some(value))
        } else {
            let shared = &*self.env.allocator.alloc(value);
            TempEntry::Shared(shared)
        };
        self.set_temp(decl_id, entry);
    }

    #[inline]
    fn restore_temp(&mut self, mark: usize) {
        while self.temp_trail.len() > mark {
            let (decl_id, prev) = self.temp_trail.pop().unwrap();
            match prev {
                Some(entry) => {
                    self.temp.insert(decl_id, entry);
                }
                None => {
                    self.temp.remove(&decl_id);
                }
            }
        }
    }

    fn alloc_cache_index(&mut self) -> u32 {
        let idx = self.next_cache_index;
        self.next_cache_index += 1;
        idx
    }

    fn declare(&mut self, identifier_id: IdentifierId) {
        let ident = &self.env.identifiers[identifier_id];
        self.declarations.insert(ident.declaration_id);
    }

    fn has_declared(&self, identifier_id: IdentifierId) -> bool {
        let ident = &self.env.identifiers[identifier_id];
        self.declarations.contains(&ident.declaration_id)
    }

    fn synthesize_name(&mut self, name: &str) -> Ident<'ir> {
        if let Some(prev) = self.synthesized_names.get(name) {
            return *prev;
        }
        let allocator = self.env.allocator;
        let mut validated = Ident::from_str_in(name, &allocator);
        let mut index = 0u32;
        while self.unique_identifiers.contains(&validated) {
            validated = format_ident!(allocator, "{name}{index}");
            index += 1;
        }
        self.unique_identifiers.insert(validated);
        self.synthesized_names.insert(Ident::from_str_in(name, &allocator), validated);
        validated
    }

    /// A new `tN` (or `TN` for JSX tags) name not used anywhere in the function,
    /// unlike `synthesize_name`, which returns the same name for the same input.
    fn fresh_temp_name(&mut self, is_jsx_tag: bool) -> Ident<'ir> {
        let (prefix, counter) = if is_jsx_tag {
            ('T', &mut self.next_jsx_temp_index)
        } else {
            ('t', &mut self.next_temp_index)
        };
        let allocator = self.env.allocator;
        loop {
            let index = *counter;
            *counter += 1;
            let candidate = format_ident!(allocator, "{prefix}{index}");
            if self.unique_identifiers.insert(candidate) {
                return candidate;
            }
        }
    }

    fn record_error(&mut self, diagnostic: OxcDiagnostic) -> Result<(), OxcDiagnostic> {
        self.env.record_error(diagnostic)
    }
}

/// Intermediate oxc-shaped function: like the Babel `CodegenFunction`, but holding
/// the arena-allocated oxc params/body so `codegen_function` can splice the memo cache.
struct OxcCompiledFunction<'a> {
    params: oxc_allocator::Box<'a, oxc::FormalParameters<'a>>,
    body: oxc_allocator::Box<'a, oxc::FunctionBody<'a>>,
    generator: bool,
    is_async: bool,
    memo_slots_used: u32,
}

/// JSX text children containing any of these characters must be wrapped in an
/// expression container (`{"..."}`) rather than emitted as raw JSX text.
const JSX_TEXT_CHILD_REQUIRES_EXPR_CONTAINER_PATTERN: &[char] = &['<', '>', '&', '{', '}'];
/// JSX string attribute values containing these characters must be wrapped in an
/// expression container.
const STRING_REQUIRES_EXPR_CONTAINER_CHARS: &str = "\"\\";

/// Reference to an lvalue target during pattern codegen.
enum LvalueRef<'a> {
    Place(&'a Place),
    Pattern(&'a Pattern<'a>),
}

struct BindingReferenceRenamer<'a, 'env> {
    allocator: &'a oxc_allocator::Allocator,
    renames: &'env FxHashMap<oxc_syntax::reference::ReferenceId, Ident<'env>>,
}

impl<'a> oxc_ast_visit::VisitMut<'a> for BindingReferenceRenamer<'a, '_> {
    fn visit_identifier_reference(&mut self, reference: &mut oxc::IdentifierReference<'a>) {
        if let Some(renamed) = reference.reference_id.get().and_then(|id| self.renames.get(&id)) {
            reference.name = renamed.as_str().into_in(self.allocator);
        }
    }
}

fn ox_number<'a>(
    ast: &oxc_ast::builder::AstBuilder<'a>,
    value: f64,
    span: Span,
) -> oxc::Expression<'a> {
    oxc_ast::ast::Expression::new_numeric_literal(span, value, None, ast)
}

/// Allocate a `&'a str` in the arena (satisfies the builders' `IntoIn` slots for
/// both `Atom` and `Str`).
fn ox_str<'a>(ast: &oxc_ast::builder::AstBuilder<'a>, s: &str) -> &'a str {
    oxc_allocator::StringBuilder::from_str_in(s, ast.allocator()).into_str()
}

/// Re-emit a TS type annotation stored on a `TypeCastExpression` into the output
/// allocator. The lowering stores the original `&TSType` AST node directly, so this
/// is a `clone_in` — no parser.
///
/// When some identifier reference inside the type has a binding rename (e.g. a
/// `typeof field` whose value binding was renamed to `field_3`), the matching
/// references in the clone are renamed in place. The clone preserves the semantic
/// `reference_id` cells, so renames apply by reference identity.
fn ox_reemit_ts_type<'a>(cx: &OxcContext<'a, '_, '_>, ty: &oxc::TSType<'_>) -> oxc::TSType<'a> {
    if cx.env.renames.is_empty() {
        return ty.clone_in_with_semantic_ids(cx.ast.allocator());
    }

    let mut cloned = ty.clone_in_with_semantic_ids(cx.ast.allocator());
    let mut renamer =
        BindingReferenceRenamer { allocator: cx.ast.allocator(), renames: &cx.env.renames };
    oxc_ast_visit::VisitMut::visit_ts_type(&mut renamer, &mut cloned);
    cloned
}

/// Re-emit an opaque TypeScript enum pass-through node. Binding renames are
/// applied because, unlike Babel, oxc's semantic renames do not mutate the
/// preserved source AST in place.
fn ox_reemit_ts_enum_declaration<'a>(
    cx: &OxcContext<'a, '_, '_>,
    declaration: &oxc::TSEnumDeclaration<'_>,
) -> oxc::TSEnumDeclaration<'a> {
    let mut cloned = declaration.clone_in_with_semantic_ids(cx.ast.allocator());
    if !cx.env.renames.is_empty() {
        let mut renamer =
            BindingReferenceRenamer { allocator: cx.ast.allocator(), renames: &cx.env.renames };
        oxc_ast_visit::VisitMut::visit_ts_enum_declaration(&mut renamer, &mut cloned);
    }
    cloned
}

/// Build `Symbol.for("<name>")`.
fn ox_symbol_for<'a>(
    ast: &oxc_ast::builder::AstBuilder<'a>,
    name: &'static str,
) -> oxc::Expression<'a> {
    let callee =
        oxc::Expression::from(oxc_ast::ast::MemberExpression::new_static_member_expression(
            SPAN,
            oxc_ast::ast::Expression::new_identifier(SPAN, "Symbol", ast),
            oxc_ast::ast::IdentifierName::new(SPAN, "for", ast),
            false,
            ast,
        ));
    oxc_ast::ast::Expression::new_call_expression(
        SPAN,
        callee,
        None,
        [oxc::Argument::from(oxc_ast::ast::Expression::new_string_literal(SPAN, name, None, ast))],
        false,
        ast,
    )
}

/// `$[index]` computed member expression (`cache_name` is already arena-allocated).
fn ox_cache_index<'a>(
    ast: &oxc_ast::builder::AstBuilder<'a>,
    cache_name: &'a str,
    index: u32,
) -> oxc::Expression<'a> {
    oxc::Expression::from(oxc_ast::ast::MemberExpression::new_computed_member_expression(
        SPAN,
        oxc_ast::ast::Expression::new_identifier(SPAN, cache_name, ast),
        ox_number(ast, index as f64, SPAN),
        false,
        ast,
    ))
}

fn ox_codegen_reactive_function<'a: 'ir, 'ir>(
    cx: &mut OxcContext<'a, 'ir, '_>,
    func: &ReactiveFunction<'ir>,
) -> Result<OxcCompiledFunction<'a>, OxcDiagnostic> {
    // A named function expression declares its private name in its own scope.
    if let Some(place) = &func.self_binding {
        let decl_id = cx.env.identifiers[place.identifier].declaration_id;
        cx.set_temp(decl_id, TempEntry::Declared);
        cx.declare(place.identifier);
    }

    // Register parameters
    for param in &func.params {
        let place = match param {
            ParamPattern::Place(p) => p,
            ParamPattern::Spread(sp) => &sp.place,
        };
        let decl_id = cx.env.identifiers[place.identifier].declaration_id;
        cx.set_temp(decl_id, TempEntry::Declared);
        cx.declare(place.identifier);
    }

    let params = ox_convert_parameters(cx, &func.params)?;
    let mut statements = ox_codegen_block(cx, &func.body)?;

    let hoisted = std::mem::take(&mut cx.hoisted);
    if !hoisted.is_empty() {
        let mut declarators: oxc_allocator::Vec<'a, oxc_ast::ast::VariableDeclarator<'a>> =
            oxc_allocator::ArenaVec::with_capacity_in(hoisted.len(), &cx.ast);
        for &name in &hoisted {
            declarators.push(oxc_ast::ast::VariableDeclarator::new(
                SPAN,
                oxc_ast::ast::BindingPattern::new_binding_identifier(
                    SPAN,
                    ox_str(&cx.ast, name.as_str()),
                    &cx.ast,
                ),
                None,
                None,
                false,
                &cx.ast,
            ));
        }
        let declaration = oxc_ast::ast::VariableDeclaration::boxed(
            SPAN,
            oxc::VariableDeclarationKind::Let,
            declarators,
            false,
            &cx.ast,
        );
        statements.insert(0, oxc::Statement::VariableDeclaration(declaration));
    }

    // Directives
    let directives = oxc_allocator::ArenaVec::from_iter_in(
        func.directives.iter().map(|d| {
            oxc_ast::ast::Directive::new(
                d.span,
                oxc_ast::ast::StringLiteral::new(
                    d.expression_span,
                    d.value.clone_in(cx.ast.allocator()),
                    None,
                    &cx.ast,
                ),
                ox_str(&cx.ast, d.value.as_str().unwrap_or(&d.raw)),
                &cx.ast,
            )
        }),
        &cx.ast,
    );

    // Remove trailing `return undefined`
    if let Some(oxc::Statement::ReturnStatement(ret)) = statements.last()
        && ret.argument.is_none()
    {
        statements.pop();
    }

    let body_span = func.body_span.or_else(|| ox_statements_span(&statements)).unwrap_or_default();
    let body = oxc_ast::ast::FunctionBody::boxed(body_span, directives, statements, &cx.ast);

    Ok(OxcCompiledFunction {
        params,
        body,
        generator: func.generator,
        is_async: func.is_async,
        memo_slots_used: cx.next_cache_index,
    })
}

fn ox_convert_parameters<'a>(
    cx: &mut OxcContext<'a, '_, '_>,
    params: &[ParamPattern],
) -> Result<oxc_allocator::Box<'a, oxc::FormalParameters<'a>>, OxcDiagnostic> {
    let mut items_vec: oxc_allocator::Vec<'a, oxc::FormalParameter<'a>> =
        oxc_allocator::ArenaVec::with_capacity_in(params.len(), &cx.ast);
    let mut rest: Option<oxc_allocator::Box<'a, oxc::FormalParameterRest<'a>>> = None;
    for param in params {
        match param {
            ParamPattern::Place(place) => {
                let binding = if place.span.is_some() {
                    ox_binding_for_identifier(cx, place.identifier, place.span)?
                } else {
                    ox_binding_for_identifier_at_span(cx, place.identifier, SPAN)?
                };
                items_vec.push(oxc_ast::ast::FormalParameter::new_plain(
                    place.span.unwrap_or_default(),
                    binding,
                    &cx.ast,
                ));
            }
            ParamPattern::Spread(spread) => {
                let binding =
                    ox_binding_for_identifier(cx, spread.place.identifier, spread.place.span)?;
                let rest_elem = oxc_ast::ast::BindingRestElement::new(
                    spread.span.or(spread.place.span).unwrap_or_default(),
                    binding,
                    &cx.ast,
                );
                rest = Some(oxc_ast::ast::FormalParameterRest::boxed(
                    spread.span.or(spread.place.span).unwrap_or_default(),
                    [],
                    rest_elem,
                    None,
                    &cx.ast,
                ));
            }
        }
    }
    let params_span = items_vec
        .first()
        .zip(items_vec.last())
        .map(|(first, last)| first.span.merge(last.span))
        .or_else(|| rest.as_ref().map(|rest| rest.span));
    Ok(oxc_ast::ast::FormalParameters::boxed(
        params_span.unwrap_or_default(),
        oxc::FormalParameterKind::FormalParameter,
        items_vec,
        rest,
        &cx.ast,
    ))
}

fn ox_binding_for_identifier<'a>(
    cx: &OxcContext<'a, '_, '_>,
    identifier_id: IdentifierId,
    span: Option<Span>,
) -> Result<oxc::BindingPattern<'a>, OxcDiagnostic> {
    let span = cx.env.identifiers[identifier_id].span.or(span).unwrap_or_default();
    ox_binding_for_identifier_at_span(cx, identifier_id, span)
}

fn ox_binding_for_identifier_at_span<'a>(
    cx: &OxcContext<'a, '_, '_>,
    identifier_id: IdentifierId,
    span: Span,
) -> Result<oxc::BindingPattern<'a>, OxcDiagnostic> {
    let name = ox_identifier_name(cx, identifier_id)?;
    Ok(oxc_ast::ast::BindingPattern::new_binding_identifier(
        span,
        ox_str(&cx.ast, name.as_str()),
        &cx.ast,
    ))
}

fn ox_identifier_name<'ir>(
    cx: &OxcContext<'_, 'ir, '_>,
    identifier_id: IdentifierId,
) -> Result<Ident<'ir>, OxcDiagnostic> {
    let ident = &cx.env.identifiers[identifier_id];
    if !cx.hoisted_names.is_empty()
        && let Some(&name) = cx.hoisted_names.get(&ident.declaration_id)
    {
        return Ok(name);
    }
    match ident.name {
        Some(crate::react_compiler_hir::IdentifierName::Named(n))
        | Some(crate::react_compiler_hir::IdentifierName::Promoted(n)) => Ok(n),
        None => Err(
            diagnostics::invariant_expected_temporaries_promoted_named_identifiers_earlier_pass(
                None,
            ),
        ),
    }
}

// =============================================================================
// Block codegen (oxc)
// =============================================================================

fn ox_codegen_block<'a: 'ir, 'ir>(
    cx: &mut OxcContext<'a, 'ir, '_>,
    block: &ReactiveBlock<'ir>,
) -> Result<oxc_allocator::Vec<'a, oxc::Statement<'a>>, OxcDiagnostic> {
    let temp_mark = cx.temp_mark();
    let result = ox_codegen_block_no_reset(cx, block);
    cx.restore_temp(temp_mark);
    result
}

fn ox_codegen_instructions<'a: 'ir, 'ir>(
    cx: &mut OxcContext<'a, 'ir, '_>,
    instructions: &[ReactiveInstruction<'ir>],
) -> Result<oxc_allocator::Vec<'a, oxc::Statement<'a>>, OxcDiagnostic> {
    let temp_mark = cx.temp_mark();
    let result = ox_codegen_instructions_no_reset(cx, instructions);
    cx.restore_temp(temp_mark);
    result
}

fn ox_codegen_instructions_no_reset<'a: 'ir, 'ir>(
    cx: &mut OxcContext<'a, 'ir, '_>,
    instructions: &[ReactiveInstruction<'ir>],
) -> Result<oxc_allocator::Vec<'a, oxc::Statement<'a>>, OxcDiagnostic> {
    let mut statements: oxc_allocator::Vec<'a, oxc::Statement<'a>> =
        oxc_allocator::ArenaVec::with_capacity_in(instructions.len(), &cx.ast);
    for instr in instructions {
        if let Some(stmt) = ox_codegen_instruction_nullable(cx, instr)? {
            statements.push(stmt);
        }
    }
    Ok(statements)
}

fn ox_codegen_block_no_reset<'a: 'ir, 'ir>(
    cx: &mut OxcContext<'a, 'ir, '_>,
    block: &ReactiveBlock<'ir>,
) -> Result<oxc_allocator::Vec<'a, oxc::Statement<'a>>, OxcDiagnostic> {
    let mut statements: oxc_allocator::Vec<'a, oxc::Statement<'a>> =
        oxc_allocator::ArenaVec::new_in(&cx.ast);
    for item in block {
        match item {
            ReactiveStatement::Instruction(instr) => {
                if let Some(stmt) = ox_codegen_instruction_nullable(cx, instr)? {
                    statements.push(stmt);
                }
            }
            ReactiveStatement::PrunedScope(PrunedReactiveScopeBlock { instructions, .. }) => {
                let scope_block = ox_codegen_block_no_reset(cx, instructions)?;
                statements.extend(scope_block);
            }
            ReactiveStatement::Scope(ReactiveScopeBlock { scope, instructions }) => {
                let temp_mark = cx.temp_mark();
                let res = ox_codegen_reactive_scope(cx, &mut statements, *scope, instructions);
                cx.restore_temp(temp_mark);
                res?;
            }
            ReactiveStatement::Terminal(term_stmt) => {
                let stmt = ox_codegen_terminal(cx, &term_stmt.terminal, term_stmt.span)?;
                let Some(stmt) = stmt else {
                    continue;
                };
                if let Some(ref label) = term_stmt.label {
                    if !label.implicit {
                        // Collapse a labeled block that wraps a single statement
                        // (`bb0: { switch {} }` -> `bb0: switch {}`). A `try` is the
                        // exception: the reference output always keeps the braces around a
                        // labeled `try` (`bb0: { try {} catch {} }`, never `bb0: try`), as
                        // the catch-binding declaration originally padded the block.
                        let inner = match stmt {
                            oxc::Statement::BlockStatement(mut bs)
                                if bs.body.len() == 1
                                    && !matches!(bs.body[0], oxc::Statement::TryStatement(_)) =>
                            {
                                bs.body.pop().unwrap()
                            }
                            other => other,
                        };
                        let label_ident = oxc_ast::ast::LabelIdentifier::new(
                            SPAN,
                            ox_codegen_label(&cx.ast, label.id),
                            &cx.ast,
                        );
                        statements.push(oxc_ast::ast::Statement::new_labeled_statement(
                            SPAN,
                            label_ident,
                            inner,
                            &cx.ast,
                        ));
                    } else if let oxc::Statement::BlockStatement(bs) = stmt {
                        let bs = bs.unbox();
                        statements.extend(bs.body);
                    } else {
                        statements.push(stmt);
                    }
                } else if let oxc::Statement::BlockStatement(bs) = stmt {
                    let bs = bs.unbox();
                    statements.extend(bs.body);
                } else {
                    statements.push(stmt);
                }
            }
        }
    }
    Ok(statements)
}

fn ox_codegen_block_statement<'a: 'ir, 'ir>(
    cx: &mut OxcContext<'a, 'ir, '_>,
    block: &ReactiveBlock<'ir>,
    source_span: Option<Span>,
) -> Result<oxc_allocator::Box<'a, oxc::BlockStatement<'a>>, OxcDiagnostic> {
    let body = ox_codegen_block(cx, block)?;
    let span = source_span.unwrap_or_default();
    Ok(oxc_ast::ast::BlockStatement::boxed(span, body, &cx.ast))
}

// =============================================================================
// Reactive scope codegen (memoization) (oxc)
// =============================================================================

fn ox_codegen_reactive_scope<'a: 'ir, 'ir>(
    cx: &mut OxcContext<'a, 'ir, '_>,
    statements: &mut oxc_allocator::Vec<'a, oxc::Statement<'a>>,
    scope_id: ScopeId,
    block: &ReactiveBlock<'ir>,
) -> Result<(), OxcDiagnostic> {
    let dep_len = cx.env.scopes[scope_id].dependencies.len();
    let mut dep_indices: SmallVec<[usize; 8]> = (0..dep_len).collect();
    if dep_indices.len() > 1 {
        let scope_deps = &cx.env.scopes[scope_id].dependencies;
        dep_indices.sort_unstable_by(|&a, &b| {
            compare_scope_dependency(&scope_deps[a], &scope_deps[b], cx.env)
        });
    }
    let mut decls: SmallVec<
        [(IdentifierId, crate::react_compiler_hir::ReactiveScopeDeclaration); 8],
    > = cx.env.scopes[scope_id].declarations.iter().copied().collect();
    if decls.len() > 1 {
        decls.sort_unstable_by(|(_id_a, a), (_id_b, b)| compare_scope_declaration(a, b, cx.env));
    }
    let scope_reassignments: SmallVec<[IdentifierId; 4]> =
        cx.env.scopes[scope_id].reassignments.iter().copied().collect();
    let reassigned_declarations: SmallVec<[DeclarationId; 4]> =
        scope_reassignments.iter().map(|id| cx.env.identifiers[*id].declaration_id).collect();

    let cache_name: &'a str =
        if !dep_indices.is_empty() || !decls.is_empty() || !scope_reassignments.is_empty() {
            let name = cx.synthesize_name("$");
            ox_str(&cx.ast, name.as_str())
        } else {
            ""
        };

    let mut cache_store_stmts: oxc_allocator::Vec<'a, oxc::Statement<'a>> =
        oxc_allocator::ArenaVec::with_capacity_in(
            dep_indices.len() + decls.len() + scope_reassignments.len(),
            &cx.ast,
        );
    let mut cache_load_stmts: oxc_allocator::Vec<'a, oxc::Statement<'a>> =
        oxc_allocator::ArenaVec::with_capacity_in(decls.len() + scope_reassignments.len(), &cx.ast);
    let mut cache_loads: SmallVec<[(&'a str, u32); 8]> = SmallVec::new();
    let mut change_exprs: SmallVec<[oxc::Expression<'a>; 8]> = SmallVec::new();

    for dep_idx in dep_indices {
        let index = cx.alloc_cache_index();
        let dep_decl_id = cx.env.identifiers
            [cx.env.scopes[scope_id].dependencies[dep_idx].identifier]
            .declaration_id;
        let mut dep_expr =
            ox_codegen_dependency(cx, &cx.env.scopes[scope_id].dependencies[dep_idx])?;
        // The scope reassigns the dependency, so read it once before the scope runs:
        // storing it afterwards would key the cache on the scope's output instead.
        let dep_value = if reassigned_declarations.contains(&dep_decl_id) {
            let temp = cx.fresh_temp_name(false);
            let name = ox_str(&cx.ast, temp.as_str());
            let binding = oxc_ast::ast::BindingPattern::new_binding_identifier(SPAN, name, &cx.ast);
            let declarator = oxc_ast::ast::VariableDeclarator::new(
                SPAN,
                binding,
                None,
                Some(dep_expr),
                false,
                &cx.ast,
            );
            statements.push(oxc::Statement::VariableDeclaration(
                oxc_ast::ast::VariableDeclaration::boxed(
                    SPAN,
                    oxc::VariableDeclarationKind::Const,
                    [declarator],
                    false,
                    &cx.ast,
                ),
            ));
            dep_expr = oxc_ast::ast::Expression::new_identifier(SPAN, name, &cx.ast);
            oxc_ast::ast::Expression::new_identifier(SPAN, name, &cx.ast)
        } else {
            ox_codegen_dependency(cx, &cx.env.scopes[scope_id].dependencies[dep_idx])?
        };
        let comparison = oxc_ast::ast::Expression::new_binary_expression(
            SPAN,
            ox_cache_index(&cx.ast, cache_name, index),
            oxc::BinaryOperator::StrictInequality,
            dep_expr,
            &cx.ast,
        );
        change_exprs.push(comparison);

        let store = oxc_ast::ast::Expression::new_assignment_expression(
            SPAN,
            oxc::AssignmentOperator::Assign,
            oxc::AssignmentTarget::from(oxc::SimpleAssignmentTarget::from(ast_member_target(
                &cx.ast, cache_name, index,
            ))),
            dep_value,
            &cx.ast,
        );
        cache_store_stmts
            .push(oxc_ast::ast::Statement::new_expression_statement(SPAN, store, &cx.ast));
    }

    let mut first_output_index: Option<u32> = None;

    for (_ident_id, decl) in &decls {
        let index = cx.alloc_cache_index();
        if first_output_index.is_none() {
            first_output_index = Some(index);
        }
        let name = ox_str(&cx.ast, ox_identifier_name(cx, decl.identifier)?.as_str());
        if !cx.has_declared(decl.identifier) {
            let binding = ox_binding_for_identifier(cx, decl.identifier, None)?;
            let declarator =
                oxc_ast::ast::VariableDeclarator::new(SPAN, binding, None, None, false, &cx.ast);
            statements.push(oxc::Statement::VariableDeclaration(
                oxc_ast::ast::VariableDeclaration::boxed(
                    SPAN,
                    oxc::VariableDeclarationKind::Let,
                    [declarator],
                    false,
                    &cx.ast,
                ),
            ));
        }
        cache_loads.push((name, index));
        cx.declare(decl.identifier);
    }

    for reassignment_id in scope_reassignments {
        let index = cx.alloc_cache_index();
        if first_output_index.is_none() {
            first_output_index = Some(index);
        }
        let name = ox_str(&cx.ast, ox_identifier_name(cx, reassignment_id)?.as_str());
        cache_loads.push((name, index));
    }

    let test_condition = if change_exprs.is_empty() {
        let first_idx = first_output_index.ok_or_else(|| {
            diagnostics::invariant_expected_scope_have_at_least_one_declaration(None)
        })?;
        oxc_ast::ast::Expression::new_binary_expression(
            SPAN,
            ox_cache_index(&cx.ast, cache_name, first_idx),
            oxc::BinaryOperator::StrictEquality,
            ox_symbol_for(&cx.ast, MEMO_CACHE_SENTINEL),
            &cx.ast,
        )
    } else {
        change_exprs
            .into_iter()
            .reduce(|acc, expr| {
                oxc_ast::ast::Expression::new_logical_expression(
                    SPAN,
                    acc,
                    oxc::LogicalOperator::Or,
                    expr,
                    &cx.ast,
                )
            })
            .unwrap()
    };

    let mut computation_body = ox_codegen_block(cx, block)?;

    for &(name, index) in &cache_loads {
        // $[index] = name
        let store = oxc_ast::ast::Expression::new_assignment_expression(
            SPAN,
            oxc::AssignmentOperator::Assign,
            oxc::AssignmentTarget::from(oxc::SimpleAssignmentTarget::from(ast_member_target(
                &cx.ast, cache_name, index,
            ))),
            oxc_ast::ast::Expression::new_identifier(SPAN, name, &cx.ast),
            &cx.ast,
        );
        cache_store_stmts
            .push(oxc_ast::ast::Statement::new_expression_statement(SPAN, store, &cx.ast));
        // name = $[index]
        let load = oxc_ast::ast::Expression::new_assignment_expression(
            SPAN,
            oxc::AssignmentOperator::Assign,
            oxc::AssignmentTarget::AssignmentTargetIdentifier(
                oxc_ast::ast::IdentifierReference::boxed(SPAN, name, &cx.ast),
            ),
            ox_cache_index(&cx.ast, cache_name, index),
            &cx.ast,
        );
        cache_load_stmts
            .push(oxc_ast::ast::Statement::new_expression_statement(SPAN, load, &cx.ast));
    }

    computation_body.extend(cache_store_stmts);

    let memo_stmt = oxc_ast::ast::Statement::new_if_statement(
        SPAN,
        test_condition,
        oxc_ast::ast::Statement::new_block_statement(SPAN, computation_body, &cx.ast),
        Some(oxc_ast::ast::Statement::new_block_statement(SPAN, cache_load_stmts, &cx.ast)),
        &cx.ast,
    );
    statements.push(memo_stmt);

    // Early return
    let early_return_value = cx.env.scopes[scope_id].early_return_value.clone();
    if let Some(ref early_return) = early_return_value {
        let early_ident = &cx.env.identifiers[early_return.value];
        let name = match &early_ident.name {
            Some(
                crate::react_compiler_hir::IdentifierName::Named(n)
                | crate::react_compiler_hir::IdentifierName::Promoted(n),
            ) => ox_str(&cx.ast, n.as_str()),
            None => {
                return Err(
                    diagnostics::invariant_expected_early_return_value_promoted_named_variable(
                        early_return.span,
                    ),
                );
            }
        };
        let test = oxc_ast::ast::Expression::new_binary_expression(
            SPAN,
            oxc_ast::ast::Expression::new_identifier(SPAN, name, &cx.ast),
            oxc::BinaryOperator::StrictInequality,
            ox_symbol_for(&cx.ast, EARLY_RETURN_SENTINEL),
            &cx.ast,
        );
        let return_stmt = oxc_ast::ast::Statement::new_return_statement(
            SPAN,
            Some(oxc_ast::ast::Expression::new_identifier(SPAN, name, &cx.ast)),
            &cx.ast,
        );
        let consequent = oxc_ast::ast::Statement::new_block_statement(SPAN, [return_stmt], &cx.ast);
        statements
            .push(oxc_ast::ast::Statement::new_if_statement(SPAN, test, consequent, None, &cx.ast));
    }

    Ok(())
}

/// Build `$[index]` as a `MemberExpression` for use as an assignment target
/// (`cache_name` is already arena-allocated).
fn ast_member_target<'a>(
    ast: &oxc_ast::builder::AstBuilder<'a>,
    cache_name: &'a str,
    index: u32,
) -> oxc::MemberExpression<'a> {
    oxc_ast::ast::MemberExpression::new_computed_member_expression(
        SPAN,
        oxc_ast::ast::Expression::new_identifier(SPAN, cache_name, ast),
        ox_number(ast, index as f64, SPAN),
        false,
        ast,
    )
}

// =============================================================================
// Terminal codegen (oxc)
// =============================================================================

fn ox_codegen_terminal<'a: 'ir, 'ir>(
    cx: &mut OxcContext<'a, 'ir, '_>,
    terminal: &ReactiveTerminal<'ir>,
    source_span: Span,
) -> Result<Option<oxc::Statement<'a>>, OxcDiagnostic> {
    match terminal {
        ReactiveTerminal::Break { target, target_kind, .. } => {
            if *target_kind == ReactiveTerminalTargetKind::Implicit {
                return Ok(None);
            }
            let label = if *target_kind == ReactiveTerminalTargetKind::Labeled {
                Some(oxc_ast::ast::LabelIdentifier::new(
                    SPAN,
                    ox_codegen_label(&cx.ast, *target),
                    &cx.ast,
                ))
            } else {
                None
            };
            Ok(Some(oxc_ast::ast::Statement::new_break_statement(source_span, label, &cx.ast)))
        }
        ReactiveTerminal::Continue { target, target_kind, .. } => {
            if *target_kind == ReactiveTerminalTargetKind::Implicit {
                return Ok(None);
            }
            let label = if *target_kind == ReactiveTerminalTargetKind::Labeled {
                Some(oxc_ast::ast::LabelIdentifier::new(
                    SPAN,
                    ox_codegen_label(&cx.ast, *target),
                    &cx.ast,
                ))
            } else {
                None
            };
            Ok(Some(oxc_ast::ast::Statement::new_continue_statement(source_span, label, &cx.ast)))
        }
        ReactiveTerminal::Return { value, .. } => {
            let expr = ox_codegen_place_to_expression(cx, value)?;
            if let oxc::Expression::Identifier(ref ident) = expr
                && ident.name == "undefined"
            {
                return Ok(Some(oxc_ast::ast::Statement::new_return_statement(
                    source_span,
                    None,
                    &cx.ast,
                )));
            }
            Ok(Some(oxc_ast::ast::Statement::new_return_statement(
                source_span,
                Some(expr),
                &cx.ast,
            )))
        }
        ReactiveTerminal::Throw { value, .. } => {
            let expr = ox_codegen_place_to_expression(cx, value)?;
            Ok(Some(oxc_ast::ast::Statement::new_throw_statement(source_span, expr, &cx.ast)))
        }
        ReactiveTerminal::If {
            test,
            consequent,
            consequent_span,
            alternate,
            alternate_span,
            ..
        } => {
            let test_expr = ox_codegen_place_to_expression(cx, test)?;
            let consequent_block = ox_codegen_block_statement(cx, consequent, *consequent_span)?;
            let consequent = oxc::Statement::BlockStatement(consequent_block);
            let alternate = if let Some(alt) = alternate {
                let body = ox_codegen_block(cx, alt)?;
                if body.is_empty() {
                    None
                } else {
                    let block_span = alternate_span.unwrap_or_default();
                    Some(oxc::Statement::new_block_statement(block_span, body, &cx.ast))
                }
            } else {
                None
            };
            Ok(Some(oxc_ast::ast::Statement::new_if_statement(
                source_span,
                test_expr,
                consequent,
                alternate,
                &cx.ast,
            )))
        }
        ReactiveTerminal::Switch { test, cases, .. } => {
            let test_expr = ox_codegen_place_to_expression(cx, test)?;
            let mut switch_cases: oxc_allocator::Vec<'a, oxc::SwitchCase<'a>> =
                oxc_allocator::ArenaVec::new_in(&cx.ast);
            for case in cases {
                let case_test = case
                    .test
                    .as_ref()
                    .map(|t| ox_codegen_place_to_expression(cx, t))
                    .transpose()?;
                let block = if let Some(block) = &case.block {
                    let body = ox_codegen_block(cx, block)?;
                    if body.is_empty() {
                        None
                    } else {
                        Some(oxc_ast::ast::BlockStatement::boxed(SPAN, body, &cx.ast))
                    }
                } else {
                    None
                };
                let consequent: oxc_allocator::Vec<'a, oxc::Statement<'a>> = match block {
                    Some(b) => oxc_allocator::ArenaVec::from_value_in(
                        oxc::Statement::BlockStatement(b),
                        &cx.ast,
                    ),
                    None => oxc_allocator::ArenaVec::new_in(&cx.ast),
                };
                switch_cases.push(oxc_ast::ast::SwitchCase::new(
                    case.span.unwrap_or_default(),
                    case_test,
                    consequent,
                    &cx.ast,
                ));
            }
            Ok(Some(oxc_ast::ast::Statement::new_switch_statement(
                source_span,
                test_expr,
                switch_cases,
                &cx.ast,
            )))
        }
        ReactiveTerminal::DoWhile { loop_block, loop_block_span, test, .. } => {
            let test_expr = ox_codegen_instruction_value_to_expression(cx, test)?;
            let body = ox_codegen_block_statement(cx, loop_block, *loop_block_span)?;
            let body = oxc::Statement::BlockStatement(body);
            Ok(Some(oxc_ast::ast::Statement::new_do_while_statement(
                source_span,
                body,
                test_expr,
                &cx.ast,
            )))
        }
        ReactiveTerminal::While { test, loop_block, loop_block_span, .. } => {
            let test_expr = ox_codegen_instruction_value_to_expression(cx, test)?;
            let body = ox_codegen_block_statement(cx, loop_block, *loop_block_span)?;
            let body = oxc::Statement::BlockStatement(body);
            Ok(Some(oxc_ast::ast::Statement::new_while_statement(
                source_span,
                test_expr,
                body,
                &cx.ast,
            )))
        }
        ReactiveTerminal::For { init, test, update, loop_block, loop_block_span, .. } => {
            let init_val = ox_codegen_for_init(cx, init)?;
            let test_expr = ox_codegen_instruction_value_to_expression(cx, test)?;
            let update_expr = update
                .as_ref()
                .map(|u| ox_codegen_instruction_value_to_expression(cx, u))
                .transpose()?;
            let body = ox_codegen_block_statement(cx, loop_block, *loop_block_span)?;
            let body = oxc::Statement::BlockStatement(body);
            Ok(Some(oxc_ast::ast::Statement::new_for_statement(
                source_span,
                init_val,
                Some(test_expr),
                update_expr,
                body,
                &cx.ast,
            )))
        }
        ReactiveTerminal::ForIn { init, loop_block, loop_block_span, left_span, span, .. } => {
            ox_codegen_for_in(cx, init, loop_block, *span, *loop_block_span, *left_span)
        }
        ReactiveTerminal::ForOf {
            init,
            test,
            loop_block,
            loop_block_span,
            left_span,
            span,
            ..
        } => ox_codegen_for_of(cx, init, test, loop_block, *span, *loop_block_span, *left_span),
        ReactiveTerminal::Label { block, block_span, .. } => {
            let body = ox_codegen_block_statement(cx, block, *block_span)?;
            Ok(Some(oxc::Statement::BlockStatement(body)))
        }
        ReactiveTerminal::Try {
            block, block_span, handler_binding, handler, handler_span, ..
        } => {
            let catch_param = match handler_binding.as_ref() {
                Some(binding) => {
                    let decl_id = cx.env.identifiers[binding.identifier].declaration_id;
                    cx.set_temp(decl_id, TempEntry::Declared);
                    let pattern = ox_binding_for_identifier(cx, binding.identifier, binding.span)?;
                    Some(oxc_ast::ast::CatchParameter::new(
                        binding.span.unwrap_or_default(),
                        pattern,
                        None,
                        &cx.ast,
                    ))
                }
                None => None,
            };
            let try_block = ox_codegen_block_statement(cx, block, *block_span)?;
            let handler_block = ox_codegen_block_statement(cx, handler, *handler_span)?;
            let handler =
                oxc_ast::ast::CatchClause::boxed(source_span, catch_param, handler_block, &cx.ast);
            Ok(Some(oxc_ast::ast::Statement::new_try_statement(
                source_span,
                try_block,
                Some(handler),
                None,
                &cx.ast,
            )))
        }
    }
}

fn ox_codegen_for_in<'a: 'ir, 'ir>(
    cx: &mut OxcContext<'a, 'ir, '_>,
    init: &ReactiveValue<'ir>,
    loop_block: &ReactiveBlock<'ir>,
    span: Option<Span>,
    loop_block_span: Option<Span>,
    left_span: Option<Span>,
) -> Result<Option<oxc::Statement<'a>>, OxcDiagnostic> {
    let ReactiveValue::SequenceExpression { instructions, .. } = init else {
        return Err(diagnostics::invariant_expected_sequence_expression_init(None));
    };
    if instructions.len() != 2 {
        cx.record_error(diagnostics::todo_support_non_trivial_inits(compact_for_loop_span(
            left_span, span,
        )))?;
        return Ok(Some(oxc_ast::ast::Statement::new_empty_statement(SPAN, &cx.ast)));
    }
    let iterable_collection = &instructions[0];
    let iterable_item = &instructions[1];
    let instr_value = get_instruction_value(&iterable_item.value)?;
    let (lval, var_decl_kind) = ox_extract_for_in_of_lval(
        cx,
        instr_value,
        "for..in",
        left_span,
        compact_for_loop_span(left_span, span),
    )?;
    let right = ox_codegen_instruction_value_to_expression(cx, &iterable_collection.value)?;
    let body = ox_codegen_block_statement(cx, loop_block, loop_block_span)?;
    let body = oxc::Statement::BlockStatement(body);
    let source_span = span.unwrap_or_default();
    let declaration_span = left_span.unwrap_or(source_span);
    let declarator =
        oxc_ast::ast::VariableDeclarator::new(declaration_span, lval, None, None, false, &cx.ast);
    let decl = oxc_ast::ast::VariableDeclaration::boxed(
        declaration_span,
        var_decl_kind,
        [declarator],
        false,
        &cx.ast,
    );
    let left = oxc::ForStatementLeft::VariableDeclaration(decl);
    Ok(Some(oxc_ast::ast::Statement::new_for_in_statement(source_span, left, right, body, &cx.ast)))
}

fn ox_codegen_for_of<'a: 'ir, 'ir>(
    cx: &mut OxcContext<'a, 'ir, '_>,
    init: &ReactiveValue<'ir>,
    test: &ReactiveValue<'ir>,
    loop_block: &ReactiveBlock<'ir>,
    span: Option<Span>,
    loop_block_span: Option<Span>,
    left_span: Option<Span>,
) -> Result<Option<oxc::Statement<'a>>, OxcDiagnostic> {
    let ReactiveValue::SequenceExpression { instructions: init_instrs, .. } = init else {
        return Err(diagnostics::invariant_expected_sequence_expression_init_2(None));
    };
    if init_instrs.len() != 1 {
        return Err(diagnostics::invariant_expected_single_expression_sequence_expression_init(
            None,
        ));
    }
    let get_iter_value = get_instruction_value(&init_instrs[0].value)?;
    let InstructionValue::GetIterator { collection, .. } = get_iter_value else {
        return Err(diagnostics::invariant_expected_get_iterator_init(None));
    };

    let ReactiveValue::SequenceExpression { instructions: test_instrs, .. } = test else {
        return Err(diagnostics::invariant_expected_sequence_expression_test(None));
    };
    if test_instrs.len() != 2 {
        cx.record_error(diagnostics::todo_support_non_trivial_inits_2(compact_for_loop_span(
            left_span, span,
        )))?;
        return Ok(Some(oxc_ast::ast::Statement::new_empty_statement(SPAN, &cx.ast)));
    }
    let iterable_item = &test_instrs[1];
    let instr_value = get_instruction_value(&iterable_item.value)?;
    let (lval, var_decl_kind) = ox_extract_for_in_of_lval(
        cx,
        instr_value,
        "for..of",
        left_span,
        compact_for_loop_span(left_span, span),
    )?;

    let right = ox_codegen_place_to_expression(cx, collection)?;
    let body = ox_codegen_block_statement(cx, loop_block, loop_block_span)?;
    let body = oxc::Statement::BlockStatement(body);
    let source_span = span.unwrap_or_default();
    let declaration_span = left_span.unwrap_or(source_span);
    let declarator =
        oxc_ast::ast::VariableDeclarator::new(declaration_span, lval, None, None, false, &cx.ast);
    let decl = oxc_ast::ast::VariableDeclaration::boxed(
        declaration_span,
        var_decl_kind,
        [declarator],
        false,
        &cx.ast,
    );
    let left = oxc::ForStatementLeft::VariableDeclaration(decl);
    Ok(Some(oxc_ast::ast::Statement::new_for_of_statement(
        source_span,
        false,
        left,
        right,
        body,
        &cx.ast,
    )))
}

/// Point at the `for` keyword instead of relying on a lowered `left_span`,
/// which can cover the complete loop for non-trivial context-variable inits.
fn compact_for_loop_span(left_span: Option<Span>, span: Option<Span>) -> Option<Span> {
    let span = span.or(left_span)?;
    Some(Span::new(span.start, span.start.saturating_add(3).min(span.end)))
}

fn ox_extract_for_in_of_lval<'a>(
    cx: &mut OxcContext<'a, '_, '_>,
    instr_value: &InstructionValue,
    context_name: &str,
    lvalue_span: Option<Span>,
    diagnostic_span: Option<Span>,
) -> Result<(oxc::BindingPattern<'a>, oxc::VariableDeclarationKind), OxcDiagnostic> {
    let (lval, kind) = match instr_value {
        InstructionValue::StoreLocal { lvalue, .. } => (
            ox_codegen_lvalue(
                cx,
                &LvalueRef::Place(&lvalue.place),
                lvalue_span,
                OxLvalueContext::Binding,
            )?,
            lvalue.kind,
        ),
        InstructionValue::Destructure { lvalue, .. } => (
            ox_codegen_lvalue(
                cx,
                &LvalueRef::Pattern(&lvalue.pattern),
                lvalue_span,
                OxLvalueContext::Binding,
            )?,
            lvalue.kind,
        ),
        InstructionValue::StoreContext { .. } => {
            cx.record_error(diagnostics::unsupported_non_trivial_init(
                context_name,
                diagnostic_span,
            ))?;
            return Ok((
                oxc_ast::ast::BindingPattern::new_binding_identifier(SPAN, "_", &cx.ast),
                oxc::VariableDeclarationKind::Let,
            ));
        }
        _ => {
            return Err(diagnostics::unexpected_collection_instruction(
                context_name,
                std::mem::discriminant(instr_value),
            ));
        }
    };
    let var_decl_kind = match kind {
        InstructionKind::Const => oxc::VariableDeclarationKind::Const,
        InstructionKind::Let => oxc::VariableDeclarationKind::Let,
        _ => {
            return Err(diagnostics::unexpected_collection_variable(kind, context_name));
        }
    };
    Ok((lval, var_decl_kind))
}

fn ox_prepend_expressions<'a>(
    ast: &oxc_ast::builder::AstBuilder<'a>,
    pending: &mut oxc_allocator::Vec<'a, oxc::Expression<'a>>,
    last: oxc::Expression<'a>,
) -> oxc::Expression<'a> {
    if pending.is_empty() {
        return last;
    }
    let mut exprs = std::mem::replace(pending, oxc_allocator::ArenaVec::new_in(ast));
    exprs.push(last);
    let span = exprs.first().unwrap().span().merge(exprs.last().unwrap().span());
    oxc_ast::ast::Expression::new_sequence_expression(span, exprs, ast)
}

fn ox_codegen_for_init<'a: 'ir, 'ir>(
    cx: &mut OxcContext<'a, 'ir, '_>,
    init: &ReactiveValue<'ir>,
) -> Result<Option<oxc::ForStatementInit<'a>>, OxcDiagnostic> {
    if let ReactiveValue::SequenceExpression { instructions, .. } = init {
        // An omitted initializer is represented by a synthetic `undefined`
        // instruction so the HIR block is not empty.
        if instructions.len() == 1
            && matches!(
                &instructions[0].value,
                ReactiveValue::Instruction(InstructionValue::Primitive {
                    value: PrimitiveValue::Undefined,
                    ..
                })
            )
        {
            return Ok(None);
        }

        // Unlike the TS implementation, hoist compiler-promoted temporaries out of
        // `for`-init sequences; upstream never emits these temporaries, whereas
        // oxc's ToNumeric member-update and reused-operand lowerings do.
        ox_hoist_sequence_declarations(cx, instructions, true);
        let body = ox_codegen_instructions(cx, instructions)?;
        let mut declarators: oxc_allocator::Vec<'a, oxc::VariableDeclarator<'a>> =
            oxc_allocator::ArenaVec::new_in(&cx.ast);
        let mut pending_exprs: oxc_allocator::Vec<'a, oxc::Expression<'a>> =
            oxc_allocator::ArenaVec::new_in(&cx.ast);
        let mut kind = oxc::VariableDeclarationKind::Const;
        let mut body_iter = body.into_iter().peekable();
        while let Some(stmt) = body_iter.next() {
            match stmt {
                oxc::Statement::ExpressionStatement(expr_stmt) => {
                    let expr = expr_stmt.unbox().expression;
                    // Fold `name = init` assignment into the last declarator when possible.
                    if let oxc::Expression::AssignmentExpression(ref assign) = expr
                        && matches!(assign.operator, oxc::AssignmentOperator::Assign)
                        && let oxc::AssignmentTarget::AssignmentTargetIdentifier(ref left_ident) =
                            assign.left
                        && let Some(top) = declarators.last_mut()
                        && let oxc::BindingPattern::BindingIdentifier(ref top_ident) = top.id
                        && top_ident.name == left_ident.name
                        && top.init.is_none()
                    {
                        if let oxc::Expression::AssignmentExpression(assign) = expr {
                            let rhs = assign.unbox().right;
                            top.init =
                                Some(ox_prepend_expressions(&cx.ast, &mut pending_exprs, rhs));
                        }
                        continue;
                    }
                    pending_exprs.push(expr);
                }
                oxc::Statement::VariableDeclaration(var_decl) => {
                    let mut var_decl = var_decl.unbox();
                    match var_decl.kind {
                        oxc::VariableDeclarationKind::Let | oxc::VariableDeclarationKind::Const => {
                        }
                        _ => {
                            return Err(
                                diagnostics::invariant_expected_let_or_const_variable_declaration(
                                    None,
                                ),
                            );
                        }
                    }
                    if matches!(var_decl.kind, oxc::VariableDeclarationKind::Let) {
                        kind = oxc::VariableDeclarationKind::Let;
                    }
                    if !pending_exprs.is_empty() {
                        let is_single_decl = var_decl.declarations.len() == 1;
                        let Some(first_decl) = var_decl.declarations.first_mut() else {
                            return Err(diagnostics::invariant_expected_variable_declaration(None));
                        };
                        if let Some(init_expr) = first_decl.init.take() {
                            first_decl.init = Some(ox_prepend_expressions(
                                &cx.ast,
                                &mut pending_exprs,
                                init_expr,
                            ));
                        } else if matches!(var_decl.kind, oxc::VariableDeclarationKind::Let) {
                            let folds_next_assign = is_single_decl
                                && matches!(
                                    (&first_decl.id, body_iter.peek()),
                                    (
                                        oxc::BindingPattern::BindingIdentifier(decl_ident),
                                        Some(oxc::Statement::ExpressionStatement(next_stmt)),
                                    ) if matches!(
                                        &next_stmt.expression,
                                        oxc::Expression::AssignmentExpression(assign)
                                            if matches!(assign.operator, oxc::AssignmentOperator::Assign)
                                                && matches!(
                                                    &assign.left,
                                                    oxc::AssignmentTarget::AssignmentTargetIdentifier(left_ident)
                                                        if left_ident.name == decl_ident.name
                                                )
                                    )
                                );
                            if !folds_next_assign {
                                let void_zero = oxc_ast::ast::Expression::new_unary_expression(
                                    SPAN,
                                    oxc::UnaryOperator::Void,
                                    ox_number(&cx.ast, 0.0, SPAN),
                                    &cx.ast,
                                );
                                first_decl.init = Some(ox_prepend_expressions(
                                    &cx.ast,
                                    &mut pending_exprs,
                                    void_zero,
                                ));
                            }
                        } else {
                            return Err(diagnostics::invariant_expected_variable_declaration(None));
                        }
                    }
                    declarators.extend(var_decl.declarations);
                }
                _ => {
                    return Err(diagnostics::invariant_expected_variable_declaration(None));
                }
            }
        }
        if declarators.is_empty() {
            if pending_exprs.is_empty() {
                return Err(diagnostics::invariant_expected_variable_declaration_init(None));
            }
            let expr = if pending_exprs.len() == 1 {
                pending_exprs.pop().unwrap()
            } else {
                let span = pending_exprs
                    .first()
                    .unwrap()
                    .span()
                    .merge(pending_exprs.last().unwrap().span());
                oxc_ast::ast::Expression::new_sequence_expression(span, pending_exprs, &cx.ast)
            };
            return Ok(Some(oxc::ForStatementInit::from(expr)));
        }
        if !pending_exprs.is_empty() {
            return Err(diagnostics::invariant_expected_variable_declaration(None));
        }
        let span = declarators.first().unwrap().span.merge(declarators.last().unwrap().span);
        let decl =
            oxc_ast::ast::VariableDeclaration::boxed(span, kind, declarators, false, &cx.ast);
        Ok(Some(oxc::ForStatementInit::VariableDeclaration(decl)))
    } else {
        let expr = ox_codegen_instruction_value_to_expression(cx, init)?;
        Ok(Some(oxc::ForStatementInit::from(expr)))
    }
}

// =============================================================================
// Per-instruction value emission (oxc).
//
// Ports the Babel reference value tree-walk (`codegen_instruction*`,
// `codegen_store_or_declare`, `emit_store`, `codegen_instruction_value`,
// `codegen_base_instruction_value`, `codegen_place`, `codegen_lvalue`,
// `codegen_argument`, `codegen_dependency`) to build oxc nodes via `AstBuilder`.
// =============================================================================

fn ox_convert_value_to_expression<'a>(
    ast: &oxc_ast::builder::AstBuilder<'a>,
    value: OxValue<'a>,
) -> oxc::Expression<'a> {
    match value {
        OxValue::Expression(e) => e,
        OxValue::JsxText(text) => {
            oxc_ast::ast::Expression::new_string_literal(text.span, text.value.as_str(), None, ast)
        }
    }
}

fn ox_codegen_instruction_nullable<'a: 'ir, 'ir>(
    cx: &mut OxcContext<'a, 'ir, '_>,
    instr: &ReactiveInstruction<'ir>,
) -> Result<Option<oxc::Statement<'a>>, OxcDiagnostic> {
    if let ReactiveValue::Instruction(ref value) = instr.value {
        match value {
            InstructionValue::LoadContext { is_compound_assignment_result: true, .. }
                if instr.lvalue.is_none() =>
            {
                // The assignment itself was already emitted. This synthetic load exists so
                // analysis can track the compound assignment's result, but an expression
                // statement does not use that result.
                return Ok(None);
            }
            InstructionValue::StoreLocal { .. }
            | InstructionValue::StoreContext { .. }
            | InstructionValue::Destructure { .. }
            | InstructionValue::DeclareLocal { .. }
            | InstructionValue::DeclareContext { .. } => {
                // `emit_store` returns an empty statement for `InstructionKind::Catch`
                // declarations: the catch parameter is emitted from the `Try` terminal's
                // handler binding, so the declaration itself has no textual form. Drop it
                // (like the other instruction paths below) so it does not surface as a
                // stray `;` at the top of the labeled block wrapping the `try`.
                let stmt = ox_codegen_store_or_declare(cx, instr, value)?;
                return Ok(stmt.filter(|s| !matches!(s, oxc::Statement::EmptyStatement(_))));
            }
            InstructionValue::StartMemoize { .. } | InstructionValue::FinishMemoize { .. } => {
                return Ok(None);
            }
            InstructionValue::Debugger { .. } => {
                return Ok(Some(oxc_ast::ast::Statement::new_debugger_statement(
                    instr.span.unwrap_or_default(),
                    &cx.ast,
                )));
            }
            InstructionValue::TSEnumDeclaration { declaration, .. } => {
                let declaration = ox_reemit_ts_enum_declaration(cx, declaration);
                return Ok(Some(oxc::Statement::TSEnumDeclaration(oxc_allocator::Box::new_in(
                    declaration,
                    &cx.ast,
                ))));
            }
            InstructionValue::ObjectMethod { lowered_func, .. } => {
                if instr.lvalue.is_none() {
                    return Err(diagnostics::expected_object_method_lvalue());
                }
                let lvalue = instr.lvalue.as_ref().unwrap();
                cx.object_methods.insert(lvalue.identifier, lowered_func.func);
                return Ok(None);
            }
            _ => {}
        }
    }
    let mut expr_value = ox_codegen_instruction_value(cx, &instr.value)?;
    ox_apply_span_to_value(&mut expr_value, instr.span);
    let stmt = ox_codegen_instruction(cx, instr, expr_value)?;
    if matches!(stmt, oxc::Statement::EmptyStatement(_)) { Ok(None) } else { Ok(Some(stmt)) }
}

fn ox_codegen_store_or_declare<'a: 'ir, 'ir>(
    cx: &mut OxcContext<'a, 'ir, '_>,
    instr: &ReactiveInstruction<'ir>,
    value: &InstructionValue<'ir>,
) -> Result<Option<oxc::Statement<'a>>, OxcDiagnostic> {
    match value {
        InstructionValue::StoreLocal { lvalue, value: val, .. } => {
            let mut kind = lvalue.kind;
            if cx.has_declared(lvalue.place.identifier) {
                kind = InstructionKind::Reassign;
            }
            let rhs = ox_codegen_place_to_expression(cx, val)?;
            ox_emit_store(cx, instr, kind, &LvalueRef::Place(&lvalue.place), Some(rhs))
        }
        InstructionValue::StoreContext { lvalue, value: val, .. } => {
            let rhs = ox_codegen_place_to_expression(cx, val)?;
            ox_emit_store(cx, instr, lvalue.kind, &LvalueRef::Place(&lvalue.place), Some(rhs))
        }
        InstructionValue::DeclareLocal { lvalue, .. }
        | InstructionValue::DeclareContext { lvalue, .. } => {
            if cx.has_declared(lvalue.place.identifier) {
                return Ok(None);
            }
            ox_emit_store(cx, instr, lvalue.kind, &LvalueRef::Place(&lvalue.place), None)
        }
        InstructionValue::Destructure { lvalue, value: val, .. } => {
            let kind = lvalue.kind;
            for place in crate::react_compiler_hir::visitors::each_pattern_operand(&lvalue.pattern)
            {
                let ident = &cx.env.identifiers[place.identifier];
                if kind != InstructionKind::Reassign && ident.name.is_none() {
                    let decl_id = ident.declaration_id;
                    cx.set_temp(decl_id, TempEntry::Declared);
                }
            }
            let rhs = ox_codegen_place_to_expression(cx, val)?;
            ox_emit_store(cx, instr, kind, &LvalueRef::Pattern(&lvalue.pattern), Some(rhs))
        }
        _ => unreachable!(),
    }
}

fn ox_emit_store<'a: 'ir, 'ir>(
    cx: &mut OxcContext<'a, 'ir, '_>,
    instr: &ReactiveInstruction<'ir>,
    kind: InstructionKind,
    lvalue: &LvalueRef<'_>,
    value: Option<oxc::Expression<'a>>,
) -> Result<Option<oxc::Statement<'a>>, OxcDiagnostic> {
    match kind {
        InstructionKind::Const => {
            if instr.lvalue.is_some() {
                return Err(
                    diagnostics::invariant_const_declaration_cannot_referenced_as_expression(
                        instr.span,
                    ),
                );
            }
            let lval = ox_codegen_lvalue(cx, lvalue, instr.span, OxLvalueContext::Binding)?;
            Ok(Some(ox_make_var_decl(
                cx,
                oxc::VariableDeclarationKind::Const,
                lval,
                value,
                instr.span,
            )))
        }
        InstructionKind::Function => {
            let lval = ox_codegen_lvalue(cx, lvalue, instr.span, OxLvalueContext::Binding)?;
            let oxc::BindingPattern::BindingIdentifier(fn_id) = lval else {
                return Err(
                    diagnostics::invariant_expected_identifier_as_function_declaration_lvalue(None),
                );
            };
            let Some(rhs) = value else {
                return Err(diagnostics::invariant_expected_function_value_function_declaration(
                    None,
                ));
            };
            match rhs {
                oxc::Expression::FunctionExpression(func_expr) => {
                    let func_expr = func_expr.unbox();
                    let decl = oxc_ast::ast::Function::boxed(
                        instr.span.unwrap_or_default(),
                        oxc::FunctionType::FunctionDeclaration,
                        Some(fn_id.unbox()),
                        func_expr.generator,
                        func_expr.r#async,
                        false,
                        func_expr.type_parameters,
                        func_expr.this_param,
                        func_expr.params,
                        func_expr.return_type,
                        func_expr.body,
                        &cx.ast,
                    );
                    Ok(Some(oxc::Statement::FunctionDeclaration(decl)))
                }
                _ => Err(diagnostics::invariant_expected_function_expression_function_declaration(
                    None,
                )),
            }
        }
        InstructionKind::Let => {
            if instr.lvalue.is_some() {
                return Err(
                    diagnostics::invariant_const_declaration_cannot_referenced_as_expression_2(
                        instr.span,
                    ),
                );
            }
            let lval = ox_codegen_lvalue(cx, lvalue, instr.span, OxLvalueContext::Binding)?;
            Ok(Some(ox_make_var_decl(
                cx,
                oxc::VariableDeclarationKind::Let,
                lval,
                value,
                instr.span,
            )))
        }
        InstructionKind::Reassign => {
            let Some(rhs) = value else {
                return Err(diagnostics::invariant_expected_value_reassignment(None));
            };
            let lval =
                ox_codegen_lvalue(cx, lvalue, instr.span, OxLvalueContext::AssignmentTarget)?;
            let target = ox_binding_pattern_to_assignment_target(cx, lval)?;
            let expr = oxc_ast::ast::Expression::new_assignment_expression(
                instr.span.unwrap_or_default(),
                oxc::AssignmentOperator::Assign,
                target,
                rhs,
                &cx.ast,
            );
            if let Some(ref lvalue_place) = instr.lvalue {
                let is_store_context = matches!(
                    &instr.value,
                    ReactiveValue::Instruction(InstructionValue::StoreContext { .. })
                );
                if !is_store_context {
                    let decl_id = cx.env.identifiers[lvalue_place.identifier].declaration_id;
                    cx.set_temp_value(decl_id, OxValue::Expression(expr));
                    return Ok(None);
                }
                let stmt = ox_codegen_instruction(cx, instr, OxValue::Expression(expr))?;
                if matches!(stmt, oxc::Statement::EmptyStatement(_)) {
                    return Ok(None);
                }
                return Ok(Some(stmt));
            }
            Ok(Some(oxc_ast::ast::Statement::new_expression_statement(
                instr.span.unwrap_or_default(),
                expr,
                &cx.ast,
            )))
        }
        InstructionKind::Catch => {
            Ok(Some(oxc_ast::ast::Statement::new_empty_statement(SPAN, &cx.ast)))
        }
        InstructionKind::HoistedLet
        | InstructionKind::HoistedConst
        | InstructionKind::HoistedFunction => Err(diagnostics::unpruned_hoisted_instruction(kind)),
    }
}

/// Build `kind id = init;` (or `kind id;` when `init` is `None`).
fn ox_make_var_decl<'a>(
    cx: &OxcContext<'a, '_, '_>,
    kind: oxc::VariableDeclarationKind,
    id: oxc::BindingPattern<'a>,
    init: Option<oxc::Expression<'a>>,
    span: Option<Span>,
) -> oxc::Statement<'a> {
    let span = span.unwrap_or_default();
    let declarator = oxc_ast::ast::VariableDeclarator::new(span, id, None, init, false, &cx.ast);
    oxc::Statement::VariableDeclaration(oxc_ast::ast::VariableDeclaration::boxed(
        span,
        kind,
        [declarator],
        false,
        &cx.ast,
    ))
}

fn ox_codegen_instruction<'a: 'ir, 'ir>(
    cx: &mut OxcContext<'a, 'ir, '_>,
    instr: &ReactiveInstruction<'ir>,
    value: OxValue<'a>,
) -> Result<oxc::Statement<'a>, OxcDiagnostic> {
    let span = instr.span.unwrap_or_default();
    let Some(ref lvalue) = instr.lvalue else {
        let expr = ox_convert_value_to_expression(&cx.ast, value);
        return Ok(oxc_ast::ast::Statement::new_expression_statement(span, expr, &cx.ast));
    };
    let ident = &cx.env.identifiers[lvalue.identifier];
    if ident.name.is_none() {
        let decl_id = ident.declaration_id;
        cx.set_temp_value(decl_id, value);
        return Ok(oxc_ast::ast::Statement::new_empty_statement(SPAN, &cx.ast));
    }
    let expr_value = ox_convert_value_to_expression(&cx.ast, value);
    let name = ox_identifier_name(cx, lvalue.identifier)?;
    if cx.has_declared(lvalue.identifier) {
        let target = oxc::AssignmentTarget::AssignmentTargetIdentifier(
            oxc_ast::ast::IdentifierReference::boxed(span, ox_str(&cx.ast, &name), &cx.ast),
        );
        let expr = oxc_ast::ast::Expression::new_assignment_expression(
            span,
            oxc::AssignmentOperator::Assign,
            target,
            expr_value,
            &cx.ast,
        );
        Ok(oxc_ast::ast::Statement::new_expression_statement(span, expr, &cx.ast))
    } else {
        let id = oxc_ast::ast::BindingPattern::new_binding_identifier(
            span,
            ox_str(&cx.ast, &name),
            &cx.ast,
        );
        Ok(ox_make_var_decl(
            cx,
            oxc::VariableDeclarationKind::Const,
            id,
            Some(expr_value),
            instr.span,
        ))
    }
}

// =============================================================================
// Instruction value codegen (oxc)
// =============================================================================

fn ox_codegen_instruction_value_to_expression<'a: 'ir, 'ir>(
    cx: &mut OxcContext<'a, 'ir, '_>,
    instr_value: &ReactiveValue<'ir>,
) -> Result<oxc::Expression<'a>, OxcDiagnostic> {
    let value = ox_codegen_instruction_value(cx, instr_value)?;
    Ok(ox_convert_value_to_expression(&cx.ast, value))
}

/// Hoist declaration-producing instructions in a sequence (value block or `for`
/// initializer) to function scope
/// so codegen emits assignment expressions instead of `VariableDeclaration`s.
/// `Destructure`, `DeclareLocal`, and `DeclareContext` are intentionally left
/// unhoisted so they continue to hit the value-block Todo diagnostic.
fn ox_hoist_sequence_declarations<'ir>(
    cx: &mut OxcContext<'_, 'ir, '_>,
    instructions: &[ReactiveInstruction<'ir>],
    only_promoted: bool,
) {
    for instr in instructions {
        let place = match &instr.value {
            ReactiveValue::Instruction(InstructionValue::StoreLocal { lvalue, .. })
                if matches!(lvalue.kind, InstructionKind::Let | InstructionKind::Const)
                    && instr.lvalue.is_none() =>
            {
                Some(lvalue.place)
            }
            ReactiveValue::Instruction(InstructionValue::StoreContext { lvalue, .. })
                if matches!(lvalue.kind, InstructionKind::Reassign) =>
            {
                instr.lvalue
            }
            ReactiveValue::Instruction(
                InstructionValue::StoreLocal { .. }
                | InstructionValue::StoreContext { .. }
                | InstructionValue::Destructure { .. }
                | InstructionValue::DeclareLocal { .. }
                | InstructionValue::DeclareContext { .. }
                | InstructionValue::StartMemoize { .. }
                | InstructionValue::FinishMemoize { .. }
                | InstructionValue::Debugger { .. }
                | InstructionValue::TSEnumDeclaration { .. }
                | InstructionValue::ObjectMethod { .. },
            ) => None,
            _ => instr.lvalue,
        };
        let Some(place) = place else { continue };
        let ident = &cx.env.identifiers[place.identifier];
        let Some(orig_name) = ident.name else { continue };
        if cx.has_declared(place.identifier) {
            continue;
        }
        let decl_id = ident.declaration_id;
        if only_promoted && !cx.env.is_promoted_declaration(decl_id) {
            continue;
        }
        let is_jsx_tag = !orig_name.value().as_bytes().first().is_some_and(u8::is_ascii_lowercase);
        let name = cx.fresh_temp_name(is_jsx_tag);
        cx.hoisted_names.insert(decl_id, name);
        cx.hoisted.push(name);
        cx.declare(place.identifier);
    }
}

fn ox_codegen_instruction_value<'a: 'ir, 'ir>(
    cx: &mut OxcContext<'a, 'ir, '_>,
    instr_value: &ReactiveValue<'ir>,
) -> Result<OxValue<'a>, OxcDiagnostic> {
    match instr_value {
        ReactiveValue::Instruction(iv) => ox_codegen_base_instruction_value(cx, iv),
        ReactiveValue::LogicalExpression { operator, left, right, .. } => {
            let left_expr = ox_codegen_instruction_value_to_expression(cx, left)?;
            let right_expr = ox_codegen_instruction_value_to_expression(cx, right)?;
            let span = left_expr.span().merge(right_expr.span());
            Ok(OxValue::Expression(oxc_ast::ast::Expression::new_logical_expression(
                span, left_expr, *operator, right_expr, &cx.ast,
            )))
        }
        ReactiveValue::ConditionalExpression { test, consequent, alternate, .. } => {
            let test_expr = ox_codegen_instruction_value_to_expression(cx, test)?;
            let cons_expr = ox_codegen_instruction_value_to_expression(cx, consequent)?;
            let alt_expr = ox_codegen_instruction_value_to_expression(cx, alternate)?;
            let span = test_expr.span().merge(alt_expr.span());
            Ok(OxValue::Expression(oxc_ast::ast::Expression::new_conditional_expression(
                span, test_expr, cons_expr, alt_expr, &cx.ast,
            )))
        }
        ReactiveValue::SequenceExpression { instructions, value, .. } => {
            // Unlike the TS implementation, hoist compiler-generated value-block
            // declarations to function scope instead of bailing out with a Todo;
            // upstream never emits these temporaries, whereas oxc's ToNumeric
            // member-update and reused-operand lowerings do.
            ox_hoist_sequence_declarations(cx, instructions, false);
            let body = ox_codegen_instructions_no_reset(cx, instructions)?;
            let mut expressions: oxc_allocator::Vec<'a, oxc::Expression<'a>> =
                oxc_allocator::ArenaVec::new_in(&cx.ast);
            for stmt in body {
                let span = stmt.span();
                match stmt {
                    oxc::Statement::ExpressionStatement(es) => {
                        expressions.push(es.unbox().expression);
                    }
                    oxc::Statement::VariableDeclaration(_) => {
                        cx.record_error(diagnostics::todo_codegen_reactive_function_codegen_instruction_value_cannot_declare_variables_value_block())?;
                        expressions.push(oxc_ast::ast::Expression::new_string_literal(
                            span,
                            "TODO handle declaration",
                            None,
                            &cx.ast,
                        ));
                    }
                    _ => {
                        cx.record_error(diagnostics::todo_codegen_reactive_function_codegen_instruction_value_handle_conversion_statement_expression())?;
                        expressions.push(oxc_ast::ast::Expression::new_string_literal(
                            span,
                            "TODO handle statement",
                            None,
                            &cx.ast,
                        ));
                    }
                }
            }
            let final_expr = ox_codegen_instruction_value_to_expression(cx, value)?;
            if expressions.is_empty() {
                Ok(OxValue::Expression(final_expr))
            } else {
                expressions.push(final_expr);
                let span =
                    expressions.first().unwrap().span().merge(expressions.last().unwrap().span());
                Ok(OxValue::Expression(oxc_ast::ast::Expression::new_sequence_expression(
                    span,
                    expressions,
                    &cx.ast,
                )))
            }
        }
        ReactiveValue::OptionalExpression { value, optional, .. } => {
            let opt_value = ox_codegen_instruction_value_to_expression(cx, value)?;
            ox_make_optional(cx, opt_value, *optional)
        }
    }
}

/// Strip a `ChainExpression` wrapper from a sub-expression so its inner element can
/// be folded into the enclosing optional chain. In oxc, `a?.b.c(d)` is a single
/// `ChainExpression` wrapping the outermost member/call; inner optional members are
/// plain members with `optional: true`. When the callee/object of an outer chain
/// element is itself a `ChainExpression`, it must be unwrapped to avoid emitting
/// spurious parens (e.g. `(a?.b)(d)` instead of `a?.b(d)`).
fn ox_unwrap_chain(expr: oxc::Expression<'_>) -> oxc::Expression<'_> {
    match expr {
        oxc::Expression::ChainExpression(chain) => oxc::Expression::from(chain.unbox().expression),
        other => other,
    }
}

/// Re-wrap a call/member expression as an optional-chaining element, mirroring the
/// Babel reference's `OptionalExpression` arm.
fn ox_make_optional<'a>(
    cx: &mut OxcContext<'a, '_, '_>,
    expr: oxc::Expression<'a>,
    optional: bool,
) -> Result<OxValue<'a>, OxcDiagnostic> {
    let span = expr.span();
    let chain_element: oxc::ChainElement<'a> = match expr {
        oxc::Expression::ChainExpression(chain) => {
            // Already a chain; update the optional flag on the head element.
            let chain = chain.unbox();
            match chain.expression {
                oxc::ChainElement::CallExpression(call) => {
                    let mut call = call.unbox();
                    call.optional = optional;
                    oxc::ChainElement::CallExpression(oxc_allocator::ArenaBox::new_in(
                        call, &cx.ast,
                    ))
                }
                oxc::ChainElement::ComputedMemberExpression(m) => {
                    let mut m = m.unbox();
                    m.optional = optional;
                    oxc::ChainElement::ComputedMemberExpression(oxc_allocator::ArenaBox::new_in(
                        m, &cx.ast,
                    ))
                }
                oxc::ChainElement::StaticMemberExpression(m) => {
                    let mut m = m.unbox();
                    m.optional = optional;
                    oxc::ChainElement::StaticMemberExpression(oxc_allocator::ArenaBox::new_in(
                        m, &cx.ast,
                    ))
                }
                other => other,
            }
        }
        oxc::Expression::CallExpression(call) => {
            let mut call = call.unbox();
            call.callee = ox_unwrap_chain(call.callee);
            oxc::ChainElement::CallExpression(oxc_ast::ast::CallExpression::boxed(
                span,
                call.callee,
                call.type_arguments,
                call.arguments,
                optional,
                &cx.ast,
            ))
        }
        oxc::Expression::ComputedMemberExpression(m) => {
            let m = m.unbox();
            oxc::ChainElement::ComputedMemberExpression(
                oxc_ast::ast::ComputedMemberExpression::boxed(
                    span,
                    ox_unwrap_chain(m.object),
                    m.expression,
                    optional,
                    &cx.ast,
                ),
            )
        }
        oxc::Expression::StaticMemberExpression(m) => {
            let m = m.unbox();
            oxc::ChainElement::StaticMemberExpression(oxc_ast::ast::StaticMemberExpression::boxed(
                span,
                ox_unwrap_chain(m.object),
                m.property,
                optional,
                &cx.ast,
            ))
        }
        _ => {
            return Err(
                diagnostics::invariant_expected_optional_value_resolve_call_or_member_expression(
                    None,
                ),
            );
        }
    };
    Ok(OxValue::Expression(oxc_ast::ast::Expression::new_chain_expression(
        span,
        chain_element,
        &cx.ast,
    )))
}

fn ox_codegen_base_instruction_value<'a: 'ir, 'ir>(
    cx: &mut OxcContext<'a, 'ir, '_>,
    iv: &InstructionValue<'ir>,
) -> Result<OxValue<'a>, OxcDiagnostic> {
    let span = iv.span().copied().unwrap_or_default();
    match iv {
        InstructionValue::Primitive { value, .. } => {
            Ok(OxValue::Expression(ox_codegen_primitive_value(&cx.ast, value, span)))
        }
        InstructionValue::BinaryExpression { operator, left, right, .. } => {
            let left_expr = ox_codegen_place_to_expression(cx, left)?;
            let right_expr = ox_codegen_place_to_expression(cx, right)?;
            Ok(OxValue::Expression(oxc_ast::ast::Expression::new_binary_expression(
                span, left_expr, *operator, right_expr, &cx.ast,
            )))
        }
        InstructionValue::UnaryExpression { operator, value, .. } => {
            let arg = ox_codegen_place_to_expression(cx, value)?;
            Ok(OxValue::Expression(oxc_ast::ast::Expression::new_unary_expression(
                span,
                ox_convert_unary_operator(operator),
                arg,
                &cx.ast,
            )))
        }
        InstructionValue::LoadLocal { place, .. } | InstructionValue::LoadContext { place, .. } => {
            let expr = ox_codegen_place_to_expression(cx, place)?;
            Ok(OxValue::Expression(expr))
        }
        InstructionValue::LoadGlobal { binding, .. } => {
            Ok(OxValue::Expression(oxc_ast::ast::Expression::new_identifier(
                span,
                ox_str(&cx.ast, binding.name().as_str()),
                &cx.ast,
            )))
        }
        InstructionValue::CallExpression { callee, args, .. } => {
            let callee_expr = ox_codegen_place_to_expression(cx, callee)?;
            let arguments = ox_codegen_arguments(cx, args)?;
            let call =
                ox_create_call_expression(cx, callee_expr, arguments, callee.identifier, span);
            Ok(OxValue::Expression(call))
        }
        InstructionValue::MethodCall { property, args, .. } => {
            let member_expr = ox_codegen_place_to_expression(cx, property)?;
            if !ox_is_member_like(&member_expr) {
                return Err(diagnostics::invalid_method_call_property(
                    ox_expression_type_name(&member_expr),
                    property.span,
                ));
            }
            let arguments = ox_codegen_arguments(cx, args)?;
            let call =
                ox_create_call_expression(cx, member_expr, arguments, property.identifier, span);
            Ok(OxValue::Expression(call))
        }
        InstructionValue::NewExpression { callee, args, .. } => {
            let callee_expr = ox_codegen_place_to_expression(cx, callee)?;
            let arguments = ox_codegen_arguments(cx, args)?;
            Ok(OxValue::Expression(oxc_ast::ast::Expression::new_new_expression(
                span,
                callee_expr,
                None,
                arguments,
                &cx.ast,
            )))
        }
        InstructionValue::ArrayExpression { elements, .. } => {
            let mut elems: oxc_allocator::Vec<'a, oxc::ArrayExpressionElement<'a>> =
                oxc_allocator::ArenaVec::new_in(&cx.ast);
            for el in elements {
                match el {
                    ArrayElement::Place(place) => {
                        let expr = ox_codegen_place_to_expression(cx, place)?;
                        elems.push(oxc::ArrayExpressionElement::from(expr));
                    }
                    ArrayElement::Spread(spread) => {
                        let arg = ox_codegen_place_to_expression(cx, &spread.place)?;
                        elems.push(oxc::ArrayExpressionElement::SpreadElement(
                            oxc_ast::ast::SpreadElement::boxed(
                                spread.span.or(spread.place.span).unwrap_or_default(),
                                arg,
                                &cx.ast,
                            ),
                        ));
                    }
                    ArrayElement::Hole => {
                        elems
                            .push(oxc_ast::ast::ArrayExpressionElement::new_elision(span, &cx.ast));
                    }
                }
            }
            Ok(OxValue::Expression(oxc_ast::ast::Expression::new_array_expression(
                span, elems, &cx.ast,
            )))
        }
        InstructionValue::ObjectExpression { properties, .. } => {
            ox_codegen_object_expression(cx, properties, span)
        }
        InstructionValue::PropertyLoad { object, property, computed, property_span, .. } => {
            let obj = ox_codegen_place_to_expression(cx, object)?;
            let member = ox_property_member(cx, obj, property, *computed, span, *property_span);
            Ok(OxValue::Expression(oxc::Expression::from(member)))
        }
        InstructionValue::PropertyStore {
            object,
            property,
            computed,
            property_span,
            value,
            ..
        } => {
            let obj = ox_codegen_place_to_expression(cx, object)?;
            let member = ox_property_member(cx, obj, property, *computed, span, *property_span);
            let val = ox_codegen_place_to_expression(cx, value)?;
            let target = oxc::AssignmentTarget::from(oxc::SimpleAssignmentTarget::from(member));
            Ok(OxValue::Expression(oxc_ast::ast::Expression::new_assignment_expression(
                span,
                oxc::AssignmentOperator::Assign,
                target,
                val,
                &cx.ast,
            )))
        }
        InstructionValue::PropertyDelete { object, property, property_span, .. } => {
            let obj = ox_codegen_place_to_expression(cx, object)?;
            let member = ox_property_member(cx, obj, property, false, span, *property_span);
            Ok(OxValue::Expression(oxc_ast::ast::Expression::new_unary_expression(
                span,
                oxc::UnaryOperator::Delete,
                oxc::Expression::from(member),
                &cx.ast,
            )))
        }
        InstructionValue::ComputedLoad { object, property, .. } => {
            let obj = ox_codegen_place_to_expression(cx, object)?;
            let prop = ox_codegen_place_to_expression(cx, property)?;
            let member = oxc_ast::ast::MemberExpression::new_computed_member_expression(
                span, obj, prop, false, &cx.ast,
            );
            Ok(OxValue::Expression(oxc::Expression::from(member)))
        }
        InstructionValue::ComputedStore { object, property, value, .. } => {
            let obj = ox_codegen_place_to_expression(cx, object)?;
            let prop = ox_codegen_place_to_expression(cx, property)?;
            let member = oxc_ast::ast::MemberExpression::new_computed_member_expression(
                span, obj, prop, false, &cx.ast,
            );
            let val = ox_codegen_place_to_expression(cx, value)?;
            let target = oxc::AssignmentTarget::from(oxc::SimpleAssignmentTarget::from(member));
            Ok(OxValue::Expression(oxc_ast::ast::Expression::new_assignment_expression(
                span,
                oxc::AssignmentOperator::Assign,
                target,
                val,
                &cx.ast,
            )))
        }
        InstructionValue::ComputedDelete { object, property, .. } => {
            let obj = ox_codegen_place_to_expression(cx, object)?;
            let prop = ox_codegen_place_to_expression(cx, property)?;
            let member = oxc_ast::ast::MemberExpression::new_computed_member_expression(
                span, obj, prop, false, &cx.ast,
            );
            Ok(OxValue::Expression(oxc_ast::ast::Expression::new_unary_expression(
                span,
                oxc::UnaryOperator::Delete,
                oxc::Expression::from(member),
                &cx.ast,
            )))
        }
        InstructionValue::RegExpLiteral { pattern, flags, .. } => {
            let regex_flags = ox_parse_regexp_flags(flags);
            let regex = oxc::RegExp {
                pattern: oxc::RegExpPattern {
                    text: ox_str(&cx.ast, pattern).into(),
                    pattern: None,
                },
                flags: regex_flags,
            };
            Ok(OxValue::Expression(oxc_ast::ast::Expression::new_reg_exp_literal(
                span, regex, None, &cx.ast,
            )))
        }
        InstructionValue::MetaProperty { meta, property, .. } => {
            debug_assert_eq!(meta.as_str(), "import");
            debug_assert_eq!(property.as_str(), "meta");
            Ok(OxValue::Expression(oxc_ast::ast::Expression::new_import_meta(span, &cx.ast)))
        }
        InstructionValue::Await { value, .. } => {
            let arg = ox_codegen_place_to_expression(cx, value)?;
            Ok(OxValue::Expression(oxc_ast::ast::Expression::new_await_expression(
                span, arg, &cx.ast,
            )))
        }
        InstructionValue::GetIterator { collection, .. } => {
            let expr = ox_codegen_place_to_expression(cx, collection)?;
            Ok(OxValue::Expression(expr))
        }
        InstructionValue::IteratorNext { iterator, .. } => {
            let expr = ox_codegen_place_to_expression(cx, iterator)?;
            Ok(OxValue::Expression(expr))
        }
        InstructionValue::NextPropertyOf { value, .. } => {
            let expr = ox_codegen_place_to_expression(cx, value)?;
            Ok(OxValue::Expression(expr))
        }
        InstructionValue::PostfixUpdateLocal { operation, lvalue, .. }
        | InstructionValue::PostfixUpdateContext { operation, lvalue, .. } => {
            let arg = ox_codegen_place_to_expression(cx, lvalue)?;
            let target = ox_expression_to_simple_assignment_target(cx, arg)?;
            Ok(OxValue::Expression(oxc_ast::ast::Expression::new_update_expression(
                span, *operation, false, target, &cx.ast,
            )))
        }
        InstructionValue::PrefixUpdateLocal { operation, lvalue, .. }
        | InstructionValue::PrefixUpdateContext { operation, lvalue, .. } => {
            let arg = ox_codegen_place_to_expression(cx, lvalue)?;
            let target = ox_expression_to_simple_assignment_target(cx, arg)?;
            Ok(OxValue::Expression(oxc_ast::ast::Expression::new_update_expression(
                span, *operation, true, target, &cx.ast,
            )))
        }
        InstructionValue::StoreLocal { lvalue, value, span: instruction_span } => {
            if lvalue.kind != InstructionKind::Reassign {
                return Err(diagnostics::unexpected_store_local_codegen());
            }
            let lval = ox_codegen_lvalue(
                cx,
                &LvalueRef::Place(&lvalue.place),
                *instruction_span,
                OxLvalueContext::AssignmentTarget,
            )?;
            let target = ox_binding_pattern_to_assignment_target(cx, lval)?;
            let rhs = ox_codegen_place_to_expression(cx, value)?;
            Ok(OxValue::Expression(oxc_ast::ast::Expression::new_assignment_expression(
                span,
                oxc::AssignmentOperator::Assign,
                target,
                rhs,
                &cx.ast,
            )))
        }
        InstructionValue::StoreGlobal { name, value, .. } => {
            let rhs = ox_codegen_place_to_expression(cx, value)?;
            let target = oxc::AssignmentTarget::AssignmentTargetIdentifier(
                oxc_ast::ast::IdentifierReference::boxed(span, ox_str(&cx.ast, name), &cx.ast),
            );
            Ok(OxValue::Expression(oxc_ast::ast::Expression::new_assignment_expression(
                span,
                oxc::AssignmentOperator::Assign,
                target,
                rhs,
                &cx.ast,
            )))
        }
        InstructionValue::FunctionExpression {
            name,
            name_span,
            name_hint,
            lowered_func,
            expr_type,
            ..
        } => ox_codegen_function_expression(
            cx,
            name,
            *name_span,
            name_hint,
            lowered_func,
            expr_type,
            span,
        ),
        InstructionValue::TaggedTemplateExpression {
            tag, quasis, subexprs, quasi_span, ..
        } => {
            let tag_expr = ox_codegen_place_to_expression(cx, tag)?;
            let mut exprs: oxc_allocator::Vec<'a, oxc::Expression<'a>> =
                oxc_allocator::ArenaVec::new_in(&cx.ast);
            for p in subexprs {
                exprs.push(ox_codegen_place_to_expression(cx, p)?);
            }
            let quasi = ox_template_literal(cx, quasis, exprs, quasi_span.unwrap_or_default());
            Ok(OxValue::Expression(oxc_ast::ast::Expression::new_tagged_template_expression(
                span, tag_expr, None, quasi, &cx.ast,
            )))
        }
        InstructionValue::TemplateLiteral { subexprs, quasis, .. } => {
            let mut exprs: oxc_allocator::Vec<'a, oxc::Expression<'a>> =
                oxc_allocator::ArenaVec::new_in(&cx.ast);
            for p in subexprs {
                exprs.push(ox_codegen_place_to_expression(cx, p)?);
            }
            let template = ox_template_literal(cx, quasis, exprs, span);
            Ok(OxValue::Expression(oxc::Expression::TemplateLiteral(
                oxc_allocator::ArenaBox::new_in(template, &cx.ast),
            )))
        }
        InstructionValue::TypeCastExpression { value, cast, .. } => {
            let expr = ox_codegen_place_to_expression(cx, value)?;
            // Re-emit the stored TS type into the output allocator (a `clone_in`, with
            // any binding renames applied to identifier references inside the type) and
            // re-wrap the inner expression, matching the baseline output.
            let wrapped = match cast {
                TypeCast::Satisfies(ta) => oxc_ast::ast::Expression::new_ts_satisfies_expression(
                    span,
                    expr,
                    ox_reemit_ts_type(cx, ta),
                    &cx.ast,
                ),
                TypeCast::As(ta) => oxc_ast::ast::Expression::new_ts_as_expression(
                    span,
                    expr,
                    ox_reemit_ts_type(cx, ta),
                    &cx.ast,
                ),
            };
            Ok(OxValue::Expression(wrapped))
        }
        InstructionValue::JSXText { value, .. } => Ok(match value.as_str() {
            Some(value) => OxValue::JsxText(oxc_ast::ast::JSXText::boxed(
                span,
                ox_str(&cx.ast, value),
                None,
                &cx.ast,
            )),
            // JSX text cannot spell a lone surrogate, so emit it as a string expression,
            // which the JSX child codegen wraps in a container.
            None => OxValue::Expression(oxc_ast::ast::Expression::new_string_literal(
                span,
                value.clone_in(cx.ast.allocator()),
                None,
                &cx.ast,
            )),
        }),
        InstructionValue::JsxExpression {
            tag,
            props,
            children,
            span,
            opening_span,
            opening_name_span,
            closing_span,
            closing_name_span,
        } => ox_codegen_jsx_expression(
            cx,
            tag,
            props,
            children,
            JsxSourceSpans {
                element: *span,
                opening: *opening_span,
                opening_name: *opening_name_span,
                closing: *closing_span,
                closing_name: *closing_name_span,
            },
        ),
        InstructionValue::JsxFragment { children, opening_span, closing_span, .. } => {
            let mut child_nodes: oxc_allocator::Vec<'a, oxc::JSXChild<'a>> =
                oxc_allocator::ArenaVec::new_in(&cx.ast);
            for child in children {
                child_nodes.push(ox_codegen_jsx_element(cx, child)?);
            }
            let opening =
                oxc_ast::ast::JSXOpeningFragment::new(opening_span.unwrap_or(span), &cx.ast);
            let closing =
                oxc_ast::ast::JSXClosingFragment::new(closing_span.unwrap_or(span), &cx.ast);
            let fragment =
                oxc_ast::ast::JSXFragment::new(span, opening, child_nodes, closing, &cx.ast);
            Ok(OxValue::Expression(oxc::Expression::JSXFragment(oxc_allocator::ArenaBox::new_in(
                fragment, &cx.ast,
            ))))
        }
        InstructionValue::StartMemoize { .. }
        | InstructionValue::FinishMemoize { .. }
        | InstructionValue::Debugger { .. }
        | InstructionValue::TSEnumDeclaration { .. }
        | InstructionValue::DeclareLocal { .. }
        | InstructionValue::DeclareContext { .. }
        | InstructionValue::Destructure { .. }
        | InstructionValue::ObjectMethod { .. }
        | InstructionValue::StoreContext { .. } => {
            Err(diagnostics::unexpected_codegen_instruction(std::mem::discriminant(iv)))
        }
    }
}

/// Build `obj.prop` / `obj[prop]` member expression from a `PropertyLiteral`.
fn ox_property_member<'a>(
    cx: &OxcContext<'a, '_, '_>,
    object: oxc::Expression<'a>,
    property: &PropertyLiteral,
    computed: bool,
    span: Span,
    property_span: Option<Span>,
) -> oxc::MemberExpression<'a> {
    let property_span = property_span.unwrap_or(span);
    match property {
        PropertyLiteral::String(s) if computed => {
            oxc_ast::ast::MemberExpression::new_computed_member_expression(
                span,
                object,
                oxc_ast::ast::Expression::new_string_literal(
                    property_span,
                    ox_str(&cx.ast, s),
                    None,
                    &cx.ast,
                ),
                false,
                &cx.ast,
            )
        }
        PropertyLiteral::String(s) => oxc_ast::ast::MemberExpression::new_static_member_expression(
            span,
            object,
            oxc_ast::ast::IdentifierName::new(property_span, ox_str(&cx.ast, s), &cx.ast),
            false,
            &cx.ast,
        ),
        PropertyLiteral::Number(n) => {
            oxc_ast::ast::MemberExpression::new_computed_member_expression(
                span,
                object,
                ox_number(&cx.ast, n.value(), property_span),
                false,
                &cx.ast,
            )
        }
    }
}

fn ox_template_literal<'a>(
    cx: &OxcContext<'a, '_, '_>,
    quasis: &[crate::react_compiler_hir::TemplateQuasi],
    expressions: oxc_allocator::Vec<'a, oxc::Expression<'a>>,
    span: Span,
) -> oxc::TemplateLiteral<'a> {
    let mut quasi_vec: oxc_allocator::Vec<'a, oxc::TemplateElement<'a>> =
        oxc_allocator::ArenaVec::new_in(&cx.ast);
    let len = quasis.len();
    for (i, q) in quasis.iter().enumerate() {
        let value = oxc::TemplateElementValue {
            raw: ox_str(&cx.ast, &q.raw).into(),
            cooked: q.cooked.map(|c| c.clone_in(cx.ast.allocator())),
        };
        quasi_vec.push(oxc_ast::ast::TemplateElement::new(q.span, value, i == len - 1, &cx.ast));
    }
    oxc_ast::ast::TemplateLiteral::new(span, quasi_vec, expressions, &cx.ast)
}

fn ox_codegen_arguments<'a>(
    cx: &mut OxcContext<'a, '_, '_>,
    args: &[PlaceOrSpread],
) -> Result<oxc_allocator::Vec<'a, oxc::Argument<'a>>, OxcDiagnostic> {
    let mut out: oxc_allocator::Vec<'a, oxc::Argument<'a>> =
        oxc_allocator::ArenaVec::new_in(&cx.ast);
    for arg in args {
        out.push(ox_codegen_argument(cx, arg)?);
    }
    Ok(out)
}

fn ox_codegen_argument<'a>(
    cx: &mut OxcContext<'a, '_, '_>,
    arg: &PlaceOrSpread,
) -> Result<oxc::Argument<'a>, OxcDiagnostic> {
    match arg {
        PlaceOrSpread::Place(place) => {
            Ok(oxc::Argument::from(ox_codegen_place_to_expression(cx, place)?))
        }
        PlaceOrSpread::Spread(spread) => {
            let expr = ox_codegen_place_to_expression(cx, &spread.place)?;
            Ok(oxc::Argument::SpreadElement(oxc_ast::ast::SpreadElement::boxed(
                spread.span.or(spread.place.span).unwrap_or_default(),
                expr,
                &cx.ast,
            )))
        }
    }
}

fn ox_is_member_like(expr: &oxc::Expression) -> bool {
    matches!(
        expr,
        oxc::Expression::StaticMemberExpression(_)
            | oxc::Expression::ComputedMemberExpression(_)
            | oxc::Expression::PrivateFieldExpression(_)
            | oxc::Expression::ChainExpression(_)
    )
}

fn ox_expression_type_name(expr: &oxc::Expression) -> &'static str {
    match expr {
        oxc::Expression::Identifier(_) => "Identifier",
        _ => "unknown",
    }
}

// =============================================================================
// Place / lvalue / dependency codegen (oxc)
// =============================================================================

fn ox_codegen_place_to_expression<'a>(
    cx: &mut OxcContext<'a, '_, '_>,
    place: &Place,
) -> Result<oxc::Expression<'a>, OxcDiagnostic> {
    let value = ox_codegen_place(cx, place)?;
    Ok(ox_convert_value_to_expression(&cx.ast, value))
}

fn ox_codegen_place<'a>(
    cx: &mut OxcContext<'a, '_, '_>,
    place: &Place,
) -> Result<OxValue<'a>, OxcDiagnostic> {
    let ident = &cx.env.identifiers[place.identifier];
    let declaration_id = ident.declaration_id;
    if let Some(tmp) = cx.temp.get_mut(&declaration_id) {
        match tmp {
            TempEntry::Owned(slot) => {
                let mut value =
                    slot.take().expect("single-use codegen temporary read more than once");
                ox_apply_span_to_value(&mut value, place.span);
                return Ok(value);
            }
            TempEntry::Shared(val) => {
                let mut value = val.clone_in_with_semantic_ids(cx.ast.allocator());
                ox_apply_span_to_value(&mut value, place.span);
                return Ok(value);
            }
            TempEntry::Declared => {}
        }
    } else if ident.name.is_none() {
        return Err(diagnostics::missing_codegen_temporary(place.identifier.index(), place.span));
    }
    let name = ox_identifier_name(cx, place.identifier)?;
    Ok(OxValue::Expression(oxc_ast::ast::Expression::new_identifier(
        place.span.unwrap_or_default(),
        ox_str(&cx.ast, &name),
        &cx.ast,
    )))
}

fn ox_codegen_lvalue<'a>(
    cx: &mut OxcContext<'a, '_, '_>,
    pattern: &LvalueRef,
    fallback_span: Option<Span>,
    context: OxLvalueContext,
) -> Result<oxc::BindingPattern<'a>, OxcDiagnostic> {
    let (pattern, span) = match pattern {
        LvalueRef::Place(place) => {
            let span = ox_lvalue_identifier_span(cx, place, fallback_span, context);
            (
                ox_binding_for_identifier_at_span(cx, place.identifier, span.unwrap_or_default()),
                span,
            )
        }
        LvalueRef::Pattern(pat) => match pat {
            Pattern::Array(arr) => {
                (ox_codegen_array_pattern(cx, arr, context), arr.span.or(fallback_span))
            }
            Pattern::Object(obj) => {
                (ox_codegen_object_pattern(cx, obj, context), obj.span.or(fallback_span))
            }
        },
    };
    let mut pattern = pattern?;
    if let Some(span) = span {
        *pattern.span_mut() = span;
    }
    Ok(pattern)
}

#[derive(Clone, Copy)]
enum OxLvalueContext {
    Binding,
    AssignmentTarget,
}

fn ox_lvalue_identifier_span(
    cx: &OxcContext<'_, '_, '_>,
    place: &Place,
    fallback_span: Option<Span>,
    context: OxLvalueContext,
) -> Option<Span> {
    let declaration_span = cx.env.identifiers[place.identifier].span;
    match context {
        OxLvalueContext::Binding => declaration_span.or(place.span).or(fallback_span),
        OxLvalueContext::AssignmentTarget => place.span.or(fallback_span).or(declaration_span),
    }
}

fn ox_codegen_array_pattern<'a>(
    cx: &mut OxcContext<'a, '_, '_>,
    pattern: &ArrayPattern,
    context: OxLvalueContext,
) -> Result<oxc::BindingPattern<'a>, OxcDiagnostic> {
    let mut elements: oxc_allocator::Vec<'a, oxc::ArrayPatternElement<'a>> =
        oxc_allocator::ArenaVec::new_in(&cx.ast);
    let mut rest: Option<oxc_allocator::Box<'a, oxc::BindingRestElement<'a>>> = None;
    for item in &pattern.items {
        match item {
            crate::react_compiler_hir::ArrayPatternElement::Place(place) => {
                let span = ox_lvalue_identifier_span(cx, place, pattern.span, context);
                elements.push(oxc::ArrayPatternElement::from(ox_binding_for_identifier_at_span(
                    cx,
                    place.identifier,
                    span.unwrap_or_default(),
                )?));
            }
            crate::react_compiler_hir::ArrayPatternElement::Spread(spread) => {
                let span = ox_lvalue_identifier_span(cx, &spread.place, pattern.span, context);
                let inner = ox_binding_for_identifier_at_span(
                    cx,
                    spread.place.identifier,
                    span.unwrap_or_default(),
                )?;
                rest = Some(oxc_ast::ast::BindingRestElement::boxed(
                    spread.span.or(spread.place.span).unwrap_or_default(),
                    inner,
                    &cx.ast,
                ));
            }
            crate::react_compiler_hir::ArrayPatternElement::Hole => {
                elements.push(oxc::ArrayPatternElement::new_elision(Span::default(), &cx.ast));
            }
        }
    }
    Ok(oxc_ast::ast::BindingPattern::new_array_pattern(
        pattern.span.unwrap_or_default(),
        elements,
        rest,
        &cx.ast,
    ))
}

fn ox_codegen_object_pattern<'a>(
    cx: &mut OxcContext<'a, '_, '_>,
    pattern: &ObjectPattern,
    context: OxLvalueContext,
) -> Result<oxc::BindingPattern<'a>, OxcDiagnostic> {
    let mut properties: oxc_allocator::Vec<'a, oxc::BindingProperty<'a>> =
        oxc_allocator::ArenaVec::new_in(&cx.ast);
    let mut rest: Option<oxc_allocator::Box<'a, oxc::BindingRestElement<'a>>> = None;
    for prop in &pattern.properties {
        match prop {
            ObjectPropertyOrSpread::Property(obj_prop) => {
                let property_span = obj_prop
                    .key
                    .span()
                    .or(obj_prop.place.span)
                    .or(pattern.span)
                    .unwrap_or_default();
                let key = ox_codegen_object_property_key(cx, &obj_prop.key, property_span)?;
                let span = ox_lvalue_identifier_span(cx, &obj_prop.place, pattern.span, context);
                let value = ox_binding_for_identifier_at_span(
                    cx,
                    obj_prop.place.identifier,
                    span.unwrap_or_default(),
                )?;
                let shorthand = matches!(
                    (&key, &value),
                    (
                        oxc::PropertyKey::StaticIdentifier(k),
                        oxc::BindingPattern::BindingIdentifier(v),
                    ) if k.name == v.name
                );
                properties.push(oxc_ast::ast::BindingProperty::new(
                    obj_prop.place.span.unwrap_or_default(),
                    key,
                    value,
                    shorthand,
                    &cx.ast,
                ));
            }
            ObjectPropertyOrSpread::Spread(spread) => {
                let span = ox_lvalue_identifier_span(cx, &spread.place, pattern.span, context);
                let inner = ox_binding_for_identifier_at_span(
                    cx,
                    spread.place.identifier,
                    span.unwrap_or_default(),
                )?;
                rest = Some(oxc_ast::ast::BindingRestElement::boxed(
                    spread.span.or(spread.place.span).unwrap_or_default(),
                    inner,
                    &cx.ast,
                ));
            }
        }
    }
    Ok(oxc_ast::ast::BindingPattern::new_object_pattern(
        pattern.span.unwrap_or_default(),
        properties,
        rest,
        &cx.ast,
    ))
}

/// Build an object pattern key.
fn ox_codegen_object_property_key<'a>(
    cx: &mut OxcContext<'a, '_, '_>,
    key: &ObjectPropertyKey,
    span: Span,
) -> Result<oxc::PropertyKey<'a>, OxcDiagnostic> {
    let span = key.span().unwrap_or(span);
    match key {
        ObjectPropertyKey::String { name, .. } => Ok(oxc::PropertyKey::new_static_string_literal(
            span,
            ox_str(&cx.ast, name),
            None,
            &cx.ast,
        )),
        ObjectPropertyKey::Identifier { name, .. } => Ok(
            oxc_ast::ast::PropertyKey::new_static_identifier(span, ox_str(&cx.ast, name), &cx.ast),
        ),
        ObjectPropertyKey::Computed { name, .. } => {
            let expr = ox_codegen_place_to_expression(cx, name)?;
            Ok(oxc::PropertyKey::from(expr))
        }
    }
}

fn ox_codegen_dependency<'a>(
    cx: &OxcContext<'a, '_, '_>,
    dep: &crate::react_compiler_hir::ReactiveScopeDependency,
) -> Result<oxc::Expression<'a>, OxcDiagnostic> {
    let name = ox_identifier_name(cx, dep.identifier)?;
    let span = dep.span.unwrap_or_default();
    let mut object =
        oxc_ast::ast::Expression::new_identifier(span, ox_str(&cx.ast, &name), &cx.ast);
    if !dep.path.is_empty() {
        let has_optional = dep.path.iter().any(|p| p.optional);
        // Build every member as a plain member expression carrying its own optional
        // flag. In oxc, an optional chain like `a.b?.c.d?.e` is a single
        // `ChainExpression` wrapping the outermost member, with inner members being
        // plain members whose `optional` flags are preserved. Wrapping each step in
        // its own `ChainExpression` would force spurious parens such as `(((a.b)?.c).d)?.e`.
        for path_entry in &dep.path {
            let member = ox_property_member(
                cx,
                object,
                &path_entry.property,
                path_entry.computed,
                span,
                path_entry.span,
            );
            object = match member {
                oxc::MemberExpression::StaticMemberExpression(m) => {
                    let m = m.unbox();
                    oxc::Expression::StaticMemberExpression(
                        oxc_ast::ast::StaticMemberExpression::boxed(
                            span,
                            m.object,
                            m.property,
                            path_entry.optional,
                            &cx.ast,
                        ),
                    )
                }
                oxc::MemberExpression::ComputedMemberExpression(m) => {
                    let m = m.unbox();
                    oxc::Expression::ComputedMemberExpression(
                        oxc_ast::ast::ComputedMemberExpression::boxed(
                            span,
                            m.object,
                            m.expression,
                            path_entry.optional,
                            &cx.ast,
                        ),
                    )
                }
                oxc::MemberExpression::PrivateFieldExpression(m) => {
                    oxc::Expression::PrivateFieldExpression(m)
                }
            };
        }
        // Wrap the whole access path in a single chain only when it actually contains
        // an optional access.
        if has_optional {
            let chain = match object {
                oxc::Expression::StaticMemberExpression(m) => {
                    oxc::ChainElement::StaticMemberExpression(m)
                }
                oxc::Expression::ComputedMemberExpression(m) => {
                    oxc::ChainElement::ComputedMemberExpression(m)
                }
                oxc::Expression::PrivateFieldExpression(m) => {
                    oxc::ChainElement::PrivateFieldExpression(m)
                }
                other => return Ok(other),
            };
            object = oxc_ast::ast::Expression::new_chain_expression(span, chain, &cx.ast);
        }
    }
    Ok(object)
}

/// Convert a `BindingPattern` (from `ox_codegen_lvalue`) into an `AssignmentTarget`
/// for reassignment / `StoreLocal` emission.
///
/// oxc models declaration binding patterns (`BindingPattern`) and assignment targets
/// (`AssignmentTarget`) as distinct node families, so a destructuring reassignment
/// like `[x] = arr` or `({a} = obj)` must be re-shaped from the pattern produced by
/// `ox_codegen_lvalue` into the corresponding assignment-target tree. Mirrors Babel,
/// which reuses the same `ArrayPattern`/`ObjectPattern` nodes as assignment LHS.
fn ox_binding_pattern_to_assignment_target<'a>(
    cx: &OxcContext<'a, '_, '_>,
    pattern: oxc::BindingPattern<'a>,
) -> Result<oxc::AssignmentTarget<'a>, OxcDiagnostic> {
    match pattern {
        oxc::BindingPattern::BindingIdentifier(id) => {
            let id = id.unbox();
            Ok(oxc::AssignmentTarget::new_assignment_target_identifier(id.span, id.name, &cx.ast))
        }
        oxc::BindingPattern::ArrayPattern(arr) => {
            let arr = arr.unbox();
            let span = arr.span;
            let mut elements: oxc_allocator::Vec<'a, oxc::ArrayAssignmentTargetElement<'a>> =
                oxc_allocator::ArenaVec::new_in(&cx.ast);
            for element in arr.elements {
                elements.push(match element {
                    oxc::ArrayPatternElement::Elision(elision) => {
                        oxc::ArrayAssignmentTargetElement::Elision(elision)
                    }
                    bp => oxc::ArrayAssignmentTargetElement::from(
                        ox_binding_pattern_to_maybe_default(cx, bp.into_binding_pattern())?,
                    ),
                });
            }
            let rest = ox_binding_rest_to_assignment_rest(cx, arr.rest)?;
            Ok(oxc::AssignmentTarget::new_array_assignment_target(span, elements, rest, &cx.ast))
        }
        oxc::BindingPattern::ObjectPattern(obj) => {
            let obj = obj.unbox();
            let span = obj.span;
            let mut properties: oxc_allocator::Vec<'a, oxc::AssignmentTargetProperty<'a>> =
                oxc_allocator::ArenaVec::new_in(&cx.ast);
            for prop in obj.properties {
                properties.push(ox_binding_property_to_assignment_property(cx, prop)?);
            }
            let rest = ox_binding_rest_to_assignment_rest(cx, obj.rest)?;
            Ok(oxc::AssignmentTarget::new_object_assignment_target(span, properties, rest, &cx.ast))
        }
        // A top-level default (`x = 1`) is not a valid assignment target on its own;
        // defaults only appear nested and are handled by `ox_binding_pattern_to_maybe_default`.
        oxc::BindingPattern::AssignmentPattern(_) => {
            Err(diagnostics::invariant_unexpected_default_destructuring_assignment_target(None))
        }
    }
}

/// Convert a `BindingPattern` element into an `AssignmentTargetMaybeDefault`, turning a
/// nested default (`[x = 1] = arr`) into an `AssignmentTargetWithDefault`.
fn ox_binding_pattern_to_maybe_default<'a>(
    cx: &OxcContext<'a, '_, '_>,
    pattern: oxc::BindingPattern<'a>,
) -> Result<oxc::AssignmentTargetMaybeDefault<'a>, OxcDiagnostic> {
    match pattern {
        oxc::BindingPattern::AssignmentPattern(assign) => {
            let assign = assign.unbox();
            let span = assign.span;
            let binding = ox_binding_pattern_to_assignment_target(cx, assign.left)?;
            Ok(oxc::AssignmentTargetMaybeDefault::new_assignment_target_with_default(
                span,
                binding,
                assign.right,
                &cx.ast,
            ))
        }
        other => Ok(oxc::AssignmentTargetMaybeDefault::from(
            ox_binding_pattern_to_assignment_target(cx, other)?,
        )),
    }
}

/// Convert an object `BindingProperty` into an `AssignmentTargetProperty`, preserving the
/// shorthand form (`{a}` / `{a = 1}`) vs the keyed form (`{a: b}` / `{a: b = 1}`).
fn ox_binding_property_to_assignment_property<'a>(
    cx: &OxcContext<'a, '_, '_>,
    prop: oxc::BindingProperty<'a>,
) -> Result<oxc::AssignmentTargetProperty<'a>, OxcDiagnostic> {
    let span = prop.span;
    if prop.shorthand {
        let (binding, init) = match prop.value {
            oxc::BindingPattern::BindingIdentifier(id) => (id.unbox(), None),
            oxc::BindingPattern::AssignmentPattern(assign) => {
                let assign = assign.unbox();
                let oxc::BindingPattern::BindingIdentifier(id) = assign.left else {
                    return Err(
                        diagnostics::invariant_expected_identifier_shorthand_destructuring_property(
                            None,
                        ),
                    );
                };
                (id.unbox(), Some(assign.right))
            }
            _ => {
                return Err(
                    diagnostics::invariant_expected_identifier_shorthand_destructuring_property_2(
                        None,
                    ),
                );
            }
        };
        let reference = oxc_ast::ast::IdentifierReference::new(binding.span, binding.name, &cx.ast);
        return Ok(oxc::AssignmentTargetProperty::new_assignment_target_property_identifier(
            span, reference, init, &cx.ast,
        ));
    }
    let binding = ox_binding_pattern_to_maybe_default(cx, prop.value)?;
    Ok(oxc::AssignmentTargetProperty::new_assignment_target_property_property(
        span, prop.key, binding, &cx.ast,
    ))
}

/// Convert a binding rest element (`...x`) into an assignment-target rest.
fn ox_binding_rest_to_assignment_rest<'a>(
    cx: &OxcContext<'a, '_, '_>,
    rest: Option<oxc_allocator::Box<'a, oxc::BindingRestElement<'a>>>,
) -> Result<Option<oxc_allocator::Box<'a, oxc::AssignmentTargetRest<'a>>>, OxcDiagnostic> {
    match rest {
        Some(rest) => {
            let rest = rest.unbox();
            let span = rest.span;
            let target = ox_binding_pattern_to_assignment_target(cx, rest.argument)?;
            Ok(Some(oxc_ast::ast::AssignmentTargetRest::boxed(span, target, &cx.ast)))
        }
        None => Ok(None),
    }
}

/// Convert an expression to a `SimpleAssignmentTarget` for update expressions.
fn ox_expression_to_simple_assignment_target<'a>(
    cx: &OxcContext<'a, '_, '_>,
    expr: oxc::Expression<'a>,
) -> Result<oxc::SimpleAssignmentTarget<'a>, OxcDiagnostic> {
    match expr {
        oxc::Expression::Identifier(id) => {
            let id = id.unbox();
            Ok(oxc::SimpleAssignmentTarget::AssignmentTargetIdentifier(
                oxc_ast::ast::IdentifierReference::boxed(id.span, id.name, &cx.ast),
            ))
        }
        oxc::Expression::StaticMemberExpression(m) => {
            Ok(oxc::SimpleAssignmentTarget::from(oxc::MemberExpression::StaticMemberExpression(m)))
        }
        oxc::Expression::ComputedMemberExpression(m) => Ok(oxc::SimpleAssignmentTarget::from(
            oxc::MemberExpression::ComputedMemberExpression(m),
        )),
        _ => Err(diagnostics::invariant_expected_simple_assignment_target_update_expression(None)),
    }
}

// =============================================================================
// Deferred sub-emitters (later batches): function/object/jsx expression codegen.
// =============================================================================

fn ox_codegen_function_expression<'a: 'ir, 'ir>(
    cx: &mut OxcContext<'a, 'ir, '_>,
    name: &Option<Ident<'ir>>,
    name_span: Option<Span>,
    name_hint: &Option<Ident<'ir>>,
    lowered_func: &crate::react_compiler_hir::LoweredFunction,
    expr_type: &FunctionExpressionType,
    span: Span,
) -> Result<OxValue<'a>, OxcDiagnostic> {
    let mut reactive_fn = build_reactive_function(&cx.env.functions[lowered_func.func], cx.env)?;
    prune_unused_labels(&mut reactive_fn, cx.env)?;
    prune_unused_lvalues(&mut reactive_fn, cx.env);
    prune_hoisted_contexts(&mut reactive_fn, cx.env)?;

    let fn_result = ox_codegen_inner_function(cx, &reactive_fn)?;

    let value = match expr_type {
        FunctionExpressionType::ArrowFunctionExpression => {
            let mut fn_result = fn_result;
            // Optimize single-return arrow functions into expression bodies.
            let single_return_arg = if fn_result.body.statements.len() == 1
                && reactive_fn.directives.is_empty()
                && matches!(
                    fn_result.body.statements.last(),
                    Some(oxc::Statement::ReturnStatement(ret)) if ret.argument.is_some()
                ) {
                let stmt = fn_result.body.statements.pop().unwrap();
                let oxc::Statement::ReturnStatement(ret) = stmt else { unreachable!() };
                ret.unbox().argument
            } else {
                None
            };
            match single_return_arg {
                Some(arg) => ox_build_arrow(
                    cx,
                    fn_result.params,
                    oxc::ArrowFunctionBody::from(arg),
                    fn_result.is_async,
                    span,
                ),
                None => ox_build_arrow(
                    cx,
                    fn_result.params,
                    oxc::ArrowFunctionBody::FunctionBody(fn_result.body),
                    fn_result.is_async,
                    span,
                ),
            }
        }
        _ => {
            let renamed_name = reactive_fn
                .self_binding
                .as_ref()
                .map(|place| ox_identifier_name(cx, place.identifier))
                .transpose()?;
            let id = renamed_name.as_ref().or(name.as_ref()).map(|n| {
                oxc_ast::ast::BindingIdentifier::new(
                    name_span.unwrap_or(span),
                    ox_str(&cx.ast, n),
                    &cx.ast,
                )
            });
            let func = oxc_ast::ast::Function::new(
                span,
                oxc::FunctionType::FunctionExpression,
                id,
                fn_result.generator,
                fn_result.is_async,
                false,
                None,
                None,
                fn_result.params,
                None,
                Some(fn_result.body),
                &cx.ast,
            );
            oxc::Expression::FunctionExpression(oxc_allocator::ArenaBox::new_in(func, &cx.ast))
        }
    };

    // enableNameAnonymousFunctions: `({ "<hint>": <fn> })["<hint>"]`
    let value =
        if cx.env.config.enable_name_anonymous_functions && name.is_none() && name_hint.is_some() {
            let hint = *name_hint.as_ref().unwrap();
            let key = oxc::PropertyKey::new_static_string_literal(
                SPAN,
                ox_str(&cx.ast, &hint),
                None,
                &cx.ast,
            );
            let prop = oxc_ast::ast::ObjectPropertyKind::new_object_property(
                SPAN, key, value, false, &cx.ast,
            );
            let object = oxc_ast::ast::Expression::new_object_expression(SPAN, [prop], &cx.ast);
            let member = oxc_ast::ast::MemberExpression::new_computed_member_expression(
                SPAN,
                object,
                oxc_ast::ast::Expression::new_string_literal(
                    SPAN,
                    ox_str(&cx.ast, &hint),
                    None,
                    &cx.ast,
                ),
                false,
                &cx.ast,
            );
            oxc::Expression::from(member)
        } else {
            value
        };

    let value = ox_maybe_outline_closure_expr(cx, lowered_func.func, value, span);
    Ok(OxValue::Expression(value))
}

/// Resolve the captured parameter names for a planned closure outline, returning
/// `None` if codegen-level invariants (inlined temporaries, hoisted value-block
/// renames, or duplicate names) make outlining unsafe.
fn ox_resolve_outline_captures<'ir>(
    cx: &OxcContext<'_, 'ir, '_>,
    func_id: FunctionId,
) -> Option<Vec<Ident<'ir>>> {
    let capture_ids = cx.closure_outline_plan.get(&func_id)?;
    let mut param_names = Vec::with_capacity(capture_ids.len());
    let mut seen = IdentHashSet::default();
    for &ident_id in capture_ids {
        let decl_id = cx.env.identifiers[ident_id].declaration_id;
        if cx.temp.get(&decl_id).is_some_and(TempEntry::has_value)
            || cx.hoisted_names.contains_key(&decl_id)
        {
            return None;
        }
        let name = ox_identifier_name(cx, ident_id).ok()?;
        if !seen.insert(name) {
            return None;
        }
        param_names.push(name);
    }
    Some(param_names)
}

/// Allocate a globally unique factory name that does not collide with any
/// program-wide UID or any identifier used inside the current function.
fn ox_alloc_outlined_closure_name<'ir>(
    cx: &mut OxcContext<'_, 'ir, '_>,
    hint: Option<&str>,
) -> Ident<'ir> {
    loop {
        let candidate = cx.env.generate_globally_unique_identifier_name(hint, Some(cx.scope));
        if cx.unique_identifiers.insert(candidate) {
            return candidate;
        }
    }
}

/// Emit `function <uid>(<params>) { return <closure_expr>; }` into
/// `cx.outlined_closures` and return the call expression `<uid>(<params>)`.
fn ox_emit_outlined_closure_factory<'a: 'ir, 'ir>(
    cx: &mut OxcContext<'a, 'ir, '_>,
    func_id: FunctionId,
    param_names: &[Ident<'ir>],
    closure_expr: oxc::Expression<'a>,
    call_span: Span,
) -> oxc::Expression<'a> {
    use crate::react_compiler::entrypoint::compile_result::{
        CodegenFunction as OxcCodegenFunction, OutlinedFunction as OxcOutlinedFunction,
    };

    let hint = {
        let inner = &cx.env.functions[func_id];
        inner.id.or(inner.name_hint)
    };
    let factory_name = ox_alloc_outlined_closure_name(cx, hint.as_deref());

    let mut formal_items: oxc_allocator::Vec<'a, oxc::FormalParameter<'a>> =
        oxc_allocator::ArenaVec::with_capacity_in(param_names.len(), &cx.ast);
    let mut call_args: oxc_allocator::Vec<'a, oxc::Argument<'a>> =
        oxc_allocator::ArenaVec::with_capacity_in(param_names.len(), &cx.ast);
    for &param_name in param_names {
        let name_str = ox_str(&cx.ast, &param_name);
        let binding = oxc_ast::ast::BindingPattern::new_binding_identifier(SPAN, name_str, &cx.ast);
        formal_items.push(oxc_ast::ast::FormalParameter::new_plain(SPAN, binding, &cx.ast));
        call_args.push(oxc::Argument::from(oxc_ast::ast::Expression::new_identifier(
            SPAN, name_str, &cx.ast,
        )));
    }

    let params = oxc_ast::ast::FormalParameters::boxed(
        SPAN,
        oxc::FormalParameterKind::FormalParameter,
        formal_items,
        None,
        &cx.ast,
    );
    let ret_stmt = oxc_ast::ast::Statement::new_return_statement(SPAN, Some(closure_expr), &cx.ast);
    let body = oxc_ast::ast::FunctionBody::boxed(
        SPAN,
        oxc_allocator::ArenaVec::new_in(&cx.ast),
        oxc_allocator::ArenaVec::from_value_in(ret_stmt, &cx.ast),
        &cx.ast,
    );
    let factory_fn = OxcCodegenFunction {
        span: None,
        id: Some(oxc_ast::ast::BindingIdentifier::new(
            SPAN,
            ox_str(&cx.ast, factory_name.as_str()),
            &cx.ast,
        )),
        params,
        body,
        generator: false,
        is_async: false,
        memo_slots_used: 0,
        outlined: Vec::new(),
    };
    cx.outlined_closures.push(OxcOutlinedFunction { func: factory_fn, fn_type: None });

    oxc_ast::ast::Expression::new_call_expression(
        call_span,
        oxc_ast::ast::Expression::new_identifier(SPAN, ox_str(&cx.ast, &factory_name), &cx.ast),
        None,
        call_args,
        false,
        &cx.ast,
    )
}

fn ox_maybe_outline_closure_expr<'a: 'ir, 'ir>(
    cx: &mut OxcContext<'a, 'ir, '_>,
    func_id: FunctionId,
    closure_expr: oxc::Expression<'a>,
    call_span: Span,
) -> oxc::Expression<'a> {
    let Some(param_names) = ox_resolve_outline_captures(cx, func_id) else {
        return closure_expr;
    };
    ox_emit_outlined_closure_factory(cx, func_id, &param_names, closure_expr, call_span)
}

fn ox_build_arrow<'a>(
    cx: &OxcContext<'a, '_, '_>,
    params: oxc_allocator::Box<'a, oxc::FormalParameters<'a>>,
    body: oxc::ArrowFunctionBody<'a>,
    is_async: bool,
    span: Span,
) -> oxc::Expression<'a> {
    oxc_ast::ast::Expression::new_arrow_function_expression(
        span, is_async, None, params, None, body, &cx.ast,
    )
}

/// Run inner-function codegen reusing `cx` and rolling back `cx.temp` via `temp_trail`
/// (eliminating per-closure `cx.temp.clone()` and `cx.fbt_operands.clone()`).
fn ox_codegen_inner_function<'a: 'ir, 'ir>(
    cx: &mut OxcContext<'a, 'ir, '_>,
    reactive_fn: &ReactiveFunction<'ir>,
) -> Result<OxcCompiledFunction<'a>, OxcDiagnostic> {
    let saved_next_cache_index = std::mem::replace(&mut cx.next_cache_index, 0);
    let saved_declarations = std::mem::take(&mut cx.declarations);
    let saved_hoisted = std::mem::take(&mut cx.hoisted);
    let saved_hoisted_names = std::mem::take(&mut cx.hoisted_names);
    let saved_object_methods = std::mem::take(&mut cx.object_methods);
    let saved_synthesized_names = std::mem::take(&mut cx.synthesized_names);
    let saved_closure_outline_plan = std::mem::take(&mut cx.closure_outline_plan);
    let temp_mark = cx.temp_mark();

    count_codegen_temp_def_uses(reactive_fn, cx.env, &mut cx.temp_def_uses);
    let result = ox_codegen_reactive_function(cx, reactive_fn);

    cx.restore_temp(temp_mark);
    cx.next_cache_index = saved_next_cache_index;
    cx.declarations = saved_declarations;
    cx.hoisted = saved_hoisted;
    cx.hoisted_names = saved_hoisted_names;
    cx.object_methods = saved_object_methods;
    cx.synthesized_names = saved_synthesized_names;
    cx.closure_outline_plan = saved_closure_outline_plan;
    result
}

fn ox_codegen_object_expression<'a: 'ir, 'ir>(
    cx: &mut OxcContext<'a, 'ir, '_>,
    properties: &[ObjectPropertyOrSpread],
    span: Span,
) -> Result<OxValue<'a>, OxcDiagnostic> {
    let mut props: oxc_allocator::Vec<'a, oxc::ObjectPropertyKind<'a>> =
        oxc_allocator::ArenaVec::new_in(&cx.ast);
    for prop in properties {
        match prop {
            ObjectPropertyOrSpread::Property(obj_prop) => {
                let property_span = obj_prop.key.span().or(obj_prop.place.span).unwrap_or(span);
                let key = ox_codegen_object_property_key(cx, &obj_prop.key, property_span)?;
                match obj_prop.property_type {
                    ObjectPropertyType::Property => {
                        let value = ox_codegen_place_to_expression(cx, &obj_prop.place)?;
                        let shorthand = matches!(
                            (&key, &value),
                            (oxc::PropertyKey::StaticIdentifier(k), oxc::Expression::Identifier(v))
                                if k.name == v.name
                        );
                        let p = oxc_ast::ast::ObjectProperty::new(
                            obj_prop.place.span.unwrap_or_default(),
                            key,
                            value,
                            shorthand,
                            &cx.ast,
                        );
                        props.push(oxc::ObjectPropertyKind::ObjectProperty(
                            oxc_allocator::ArenaBox::new_in(p, &cx.ast),
                        ));
                    }
                    ObjectPropertyType::Method => {
                        let Some(&method_fn_id) = cx.object_methods.get(&obj_prop.place.identifier)
                        else {
                            return Err(diagnostics::invariant_expected_object_method_instruction(
                                None,
                            ));
                        };

                        let mut reactive_fn =
                            build_reactive_function(&cx.env.functions[method_fn_id], cx.env)?;
                        prune_unused_labels(&mut reactive_fn, cx.env)?;
                        prune_unused_lvalues(&mut reactive_fn, cx.env);

                        let fn_result = ox_codegen_inner_function(cx, &reactive_fn)?;
                        let method = oxc_ast::ast::Function::boxed(
                            property_span,
                            oxc::FunctionType::FunctionExpression,
                            None,
                            fn_result.generator,
                            fn_result.is_async,
                            false,
                            None,
                            None,
                            fn_result.params,
                            None,
                            Some(fn_result.body),
                            &cx.ast,
                        );
                        if is_static_outlineable_method_key(&obj_prop.key)
                            && let Some(param_names) = ox_resolve_outline_captures(cx, method_fn_id)
                        {
                            // Preserve exact method semantics (non-constructible,
                            // `.prototype === undefined`, matching `.name`) by returning
                            // `{ <key>(...) { ... } }.<key>` from the factory.
                            let factory_key =
                                ox_codegen_object_property_key(cx, &obj_prop.key, SPAN)?;
                            let method_prop = oxc_ast::ast::ObjectPropertyKind::new_method_property(
                                SPAN,
                                oxc::ObjectMethodKind::Method,
                                factory_key,
                                method,
                                &cx.ast,
                            );
                            let wrapper_obj = oxc_ast::ast::Expression::new_object_expression(
                                SPAN,
                                [method_prop],
                                &cx.ast,
                            );
                            let method_expr = match &obj_prop.key {
                                ObjectPropertyKey::Identifier { name, .. } => oxc::Expression::from(
                                    oxc_ast::ast::MemberExpression::new_static_member_expression(
                                        SPAN,
                                        wrapper_obj,
                                        oxc_ast::ast::IdentifierName::new(
                                            SPAN,
                                            ox_str(&cx.ast, name),
                                            &cx.ast,
                                        ),
                                        false,
                                        &cx.ast,
                                    ),
                                ),
                                ObjectPropertyKey::String { name, .. } => oxc::Expression::from(
                                    oxc_ast::ast::MemberExpression::new_computed_member_expression(
                                        SPAN,
                                        wrapper_obj,
                                        oxc_ast::ast::Expression::new_string_literal(
                                            SPAN,
                                            ox_str(&cx.ast, name),
                                            None,
                                            &cx.ast,
                                        ),
                                        false,
                                        &cx.ast,
                                    ),
                                ),
                                ObjectPropertyKey::Computed { .. } => unreachable!(),
                            };
                            let call_expr = ox_emit_outlined_closure_factory(
                                cx,
                                method_fn_id,
                                &param_names,
                                method_expr,
                                property_span,
                            );
                            props.push(oxc_ast::ast::ObjectPropertyKind::new_object_property(
                                obj_prop.place.span.unwrap_or_default(),
                                key,
                                call_expr,
                                false,
                                &cx.ast,
                            ));
                        } else {
                            props.push(oxc::ObjectPropertyKind::new_method_property(
                                obj_prop.place.span.unwrap_or_default(),
                                oxc::ObjectMethodKind::Method,
                                key,
                                method,
                                &cx.ast,
                            ));
                        }
                    }
                }
            }
            ObjectPropertyOrSpread::Spread(spread) => {
                let arg = ox_codegen_place_to_expression(cx, &spread.place)?;
                let spread_el = oxc_ast::ast::SpreadElement::new(
                    spread.span.or(spread.place.span).unwrap_or_default(),
                    arg,
                    &cx.ast,
                );
                props.push(oxc::ObjectPropertyKind::SpreadProperty(
                    oxc_allocator::ArenaBox::new_in(spread_el, &cx.ast),
                ));
            }
        }
    }
    Ok(OxValue::Expression(oxc_ast::ast::Expression::new_object_expression(span, props, &cx.ast)))
}

// =============================================================================
// JSX codegen (oxc)
// =============================================================================

#[derive(Clone, Copy)]
struct JsxSourceSpans {
    element: Option<Span>,
    opening: Option<Span>,
    opening_name: Option<Span>,
    closing: Option<Span>,
    closing_name: Option<Span>,
}

fn ox_codegen_jsx_expression<'a: 'ir, 'ir>(
    cx: &mut OxcContext<'a, 'ir, '_>,
    tag: &JsxTag,
    props: &[JsxAttribute],
    children: &Option<oxc_allocator::Vec<'ir, Place>>,
    spans: JsxSourceSpans,
) -> Result<OxValue<'a>, OxcDiagnostic> {
    let opening_span = spans.opening.or(spans.element).unwrap_or_default();
    let opening_name_span = spans.opening_name.unwrap_or(opening_span);
    let mut attributes: oxc_allocator::Vec<'a, oxc::JSXAttributeItem<'a>> =
        oxc_allocator::ArenaVec::new_in(&cx.ast);
    for attr in props {
        attributes.push(ox_codegen_jsx_attribute(cx, attr)?);
    }

    let (tag_value, is_fbt_tag) = match tag {
        JsxTag::Place(place) => (ox_codegen_place_to_expression(cx, place)?, false),
        JsxTag::Builtin(builtin) => {
            let is_fbt = SINGLE_CHILD_FBT_TAGS.contains(&builtin.name.as_str());
            (
                oxc_ast::ast::Expression::new_string_literal(
                    opening_name_span,
                    ox_str(&cx.ast, &builtin.name),
                    None,
                    &cx.ast,
                ),
                is_fbt,
            )
        }
    };

    let opening_name = ox_expression_to_jsx_tag(cx, &tag_value, opening_name_span)?;

    let mut child_nodes: oxc_allocator::Vec<'a, oxc::JSXChild<'a>> =
        oxc_allocator::ArenaVec::new_in(&cx.ast);
    if let Some(c) = children {
        for child in c {
            if is_fbt_tag {
                child_nodes.push(ox_codegen_jsx_fbt_child_element(cx, child)?);
            } else {
                child_nodes.push(ox_codegen_jsx_element(cx, child)?);
            }
        }
    }

    let is_self_closing = children.is_none();
    let opening = oxc_ast::ast::JSXOpeningElement::boxed(
        opening_span,
        opening_name,
        None,
        attributes,
        &cx.ast,
    );
    let closing = if is_self_closing {
        None
    } else {
        let closing_span = spans.closing.or(spans.element).unwrap_or_default();
        let closing_name_span = spans.closing_name.unwrap_or(closing_span);
        let closing_name = ox_expression_to_jsx_tag(cx, &tag_value, closing_name_span)?;
        Some(oxc_ast::ast::JSXClosingElement::boxed(closing_span, closing_name, &cx.ast))
    };
    let element = oxc::Expression::new_jsx_element(
        spans.element.unwrap_or_default(),
        opening,
        child_nodes,
        closing,
        &cx.ast,
    );
    Ok(OxValue::Expression(element))
}

fn ox_string_requires_expr_container(s: &str) -> bool {
    for c in s.chars() {
        if STRING_REQUIRES_EXPR_CONTAINER_CHARS.contains(c) {
            return true;
        }
        let code = c as u32;
        if code <= 0x1F || code == 0x7F || (0x80..=0x9F).contains(&code) || code >= 0xA0 {
            return true;
        }
    }
    false
}

fn ox_encode_jsx_text(raw: &str) -> Cow<'_, str> {
    if !raw.bytes().any(|b| matches!(b, b'&' | b'<' | b'>' | b'{' | b'}')) {
        return Cow::Borrowed(raw);
    }
    let mut escaped = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '{' => escaped.push_str("&#123;"),
            '}' => escaped.push_str("&#125;"),
            _ => escaped.push(ch),
        }
    }
    Cow::Owned(escaped)
}

fn ox_codegen_jsx_attribute<'a>(
    cx: &mut OxcContext<'a, '_, '_>,
    attr: &JsxAttribute,
) -> Result<oxc::JSXAttributeItem<'a>, OxcDiagnostic> {
    match attr {
        JsxAttribute::Attribute { name, name_span, place } => {
            let name_span = name_span.or(place.span).unwrap_or_default();
            let value_span = place.span.unwrap_or(name_span);
            let span = name_span.merge(value_span);
            let prop_name = if let Some((ns, local_name)) = name.split_once(':') {
                let namespace =
                    oxc_ast::ast::JSXIdentifier::new(name_span, ox_str(&cx.ast, ns), &cx.ast);
                let local = oxc_ast::ast::JSXIdentifier::new(
                    name_span,
                    ox_str(&cx.ast, local_name),
                    &cx.ast,
                );
                oxc_ast::ast::JSXAttributeName::new_namespaced_name(
                    name_span, namespace, local, &cx.ast,
                )
            } else {
                oxc_ast::ast::JSXAttributeName::new_identifier(
                    name_span,
                    ox_str(&cx.ast, name),
                    &cx.ast,
                )
            };

            let is_fbt_operand = cx.fbt_operands.contains(&place.identifier);
            let inner_value = ox_codegen_place_to_expression(cx, place)?;
            let attr_value = match inner_value {
                oxc::Expression::StringLiteral(ref s)
                    if s.value.as_str().is_some_and(|value| {
                        !ox_string_requires_expr_container(value) || is_fbt_operand
                    }) =>
                {
                    let value = s.value;
                    Some(oxc_ast::ast::JSXAttributeValue::new_string_literal(
                        value_span, value, None, &cx.ast,
                    ))
                }
                _ => {
                    let expr = oxc::JSXExpression::from(inner_value);
                    Some(oxc_ast::ast::JSXAttributeValue::new_expression_container(
                        value_span, expr, &cx.ast,
                    ))
                }
            };
            Ok(oxc_ast::ast::JSXAttributeItem::new_attribute(span, prop_name, attr_value, &cx.ast))
        }
        JsxAttribute::SpreadAttribute { argument, span } => {
            let expr = ox_codegen_place_to_expression(cx, argument)?;
            Ok(oxc_ast::ast::JSXAttributeItem::new_spread_attribute(
                span.or(argument.span).unwrap_or_default(),
                expr,
                &cx.ast,
            ))
        }
    }
}

fn ox_codegen_jsx_element<'a>(
    cx: &mut OxcContext<'a, '_, '_>,
    place: &Place,
) -> Result<oxc::JSXChild<'a>, OxcDiagnostic> {
    let value = ox_codegen_place(cx, place)?;
    match value {
        OxValue::JsxText(text) => {
            let span = text.span;
            let raw = text.value.as_str();
            if raw.contains(JSX_TEXT_CHILD_REQUIRES_EXPR_CONTAINER_PATTERN) {
                let lit =
                    oxc_ast::ast::Expression::new_string_literal(span, text.value, None, &cx.ast);
                Ok(oxc_ast::ast::JSXChild::new_expression_container(
                    span,
                    oxc::JSXExpression::from(lit),
                    &cx.ast,
                ))
            } else {
                // `raw` contains none of `<`, `>`, `&`, `{`, `}`, so `text.value`
                // needs no entity encoding and is already in `cx.ast.allocator()`.
                Ok(oxc_ast::ast::JSXChild::new_text(span, text.value, None, &cx.ast))
            }
        }
        OxValue::Expression(oxc::Expression::JSXElement(elem)) => {
            let elem = elem.unbox();
            Ok(oxc_ast::ast::JSXChild::new_element(
                elem.span,
                elem.opening_element,
                elem.children,
                elem.closing_element,
                &cx.ast,
            ))
        }
        OxValue::Expression(oxc::Expression::JSXFragment(frag)) => {
            let frag = frag.unbox();
            Ok(oxc_ast::ast::JSXChild::new_fragment(
                frag.span,
                frag.opening_fragment,
                frag.children,
                frag.closing_fragment,
                &cx.ast,
            ))
        }
        OxValue::Expression(expr) => {
            let span = expr.span();
            Ok(oxc_ast::ast::JSXChild::new_expression_container(
                span,
                oxc::JSXExpression::from(expr),
                &cx.ast,
            ))
        }
    }
}

fn ox_codegen_jsx_fbt_child_element<'a>(
    cx: &mut OxcContext<'a, '_, '_>,
    place: &Place,
) -> Result<oxc::JSXChild<'a>, OxcDiagnostic> {
    let value = ox_codegen_place(cx, place)?;
    match value {
        OxValue::JsxText(text) => {
            let span = text.span;
            let value = match ox_encode_jsx_text(text.value.as_str()) {
                Cow::Borrowed(_) => text.value,
                Cow::Owned(encoded) => ox_str(&cx.ast, &encoded).into(),
            };
            Ok(oxc_ast::ast::JSXChild::new_text(span, value, None, &cx.ast))
        }
        OxValue::Expression(oxc::Expression::JSXElement(elem)) => {
            let elem = elem.unbox();
            Ok(oxc_ast::ast::JSXChild::new_element(
                elem.span,
                elem.opening_element,
                elem.children,
                elem.closing_element,
                &cx.ast,
            ))
        }
        OxValue::Expression(expr) => {
            let span = expr.span();
            Ok(oxc_ast::ast::JSXChild::new_expression_container(
                span,
                oxc::JSXExpression::from(expr),
                &cx.ast,
            ))
        }
    }
}

/// Build a `JSXElementName` from a tag expression.
///
/// JSX determines whether an identifier tag is intrinsic from its spelling. React Compiler may
/// rewrite a component reference to a lowercase identifier, so reconstruct that distinction here
/// instead of preserving the expression kind from HIR.
fn ox_expression_to_jsx_tag<'a>(
    cx: &OxcContext<'a, '_, '_>,
    expr: &oxc::Expression<'a>,
    span: Span,
) -> Result<oxc::JSXElementName<'a>, OxcDiagnostic> {
    match expr {
        oxc::Expression::Identifier(ident) => {
            if ident.name.as_bytes().first().is_some_and(u8::is_ascii_lowercase) {
                Ok(oxc_ast::ast::JSXElementName::new_identifier(span, ident.name, &cx.ast))
            } else {
                Ok(oxc_ast::ast::JSXElementName::new_identifier_reference(
                    span, ident.name, &cx.ast,
                ))
            }
        }
        oxc::Expression::StaticMemberExpression(_)
        | oxc::Expression::ComputedMemberExpression(_) => {
            let member = ox_convert_member_expression_to_jsx(cx, expr, span)?;
            Ok(oxc_ast::ast::JSXElementName::new_member_expression(
                span, member.0, member.1, &cx.ast,
            ))
        }
        oxc::Expression::StringLiteral(s) => {
            let tag_text = s.value.as_str().ok_or_else(|| {
                diagnostics::invariant_expected_jsx_tag_identifier_or_string(Some(span))
            })?;
            if let Some((ns, local)) = tag_text.split_once(':') {
                let namespace = oxc_ast::ast::JSXIdentifier::new(span, ns, &cx.ast);
                let name = oxc_ast::ast::JSXIdentifier::new(span, local, &cx.ast);
                Ok(oxc_ast::ast::JSXElementName::new_namespaced_name(
                    span, namespace, name, &cx.ast,
                ))
            } else {
                Ok(oxc_ast::ast::JSXElementName::new_identifier(span, tag_text, &cx.ast))
            }
        }
        _ => Err(diagnostics::invariant_expected_jsx_tag_identifier_or_string(None)),
    }
}

/// Convert an oxc member expression into a JSX member expression's
/// `(object, property)` pair.
fn ox_convert_member_expression_to_jsx<'a>(
    cx: &OxcContext<'a, '_, '_>,
    expr: &oxc::Expression<'a>,
    span: Span,
) -> Result<(oxc::JSXMemberExpressionObject<'a>, oxc::JSXIdentifier<'a>), OxcDiagnostic> {
    let oxc::Expression::StaticMemberExpression(me) = expr else {
        return Err(diagnostics::invariant_expected_jsx_member_expression_property_string(None));
    };
    let property = oxc_ast::ast::JSXIdentifier::new(span, me.property.name, &cx.ast);
    let object = match &me.object {
        oxc::Expression::Identifier(ident) => {
            oxc_ast::ast::JSXMemberExpressionObject::new_identifier_reference(
                span, ident.name, &cx.ast,
            )
        }
        oxc::Expression::StaticMemberExpression(_) => {
            let inner = ox_convert_member_expression_to_jsx(cx, &me.object, span)?;
            oxc_ast::ast::JSXMemberExpressionObject::new_member_expression(
                span, inner.0, inner.1, &cx.ast,
            )
        }
        _ => {
            return Err(diagnostics::invariant_expected_jsx_member_expression_identifier_or_nested_member_expression(None));
        }
    };
    Ok((object, property))
}

/// `GuardKind` runtime constants, synced with `react-compiler-runtime`'s enum
/// (TS `Utils/RuntimeDiagnosticConstants.ts`).
#[derive(Clone, Copy)]
enum GuardKind {
    PushHookGuard = 0,
    PopHookGuard = 1,
    AllowHook = 2,
    DisallowHook = 3,
}

/// `$dispatcherGuard(<kind>);` — `guard_name` must already be arena-allocated.
fn ox_dispatcher_guard_stmt<'a>(
    ast: &oxc_ast::builder::AstBuilder<'a>,
    guard_name: &'a str,
    kind: GuardKind,
) -> oxc::Statement<'a> {
    let call = oxc_ast::ast::Expression::new_call_expression(
        SPAN,
        oxc_ast::ast::Expression::new_identifier(SPAN, guard_name, ast),
        None,
        [oxc_ast::ast::Argument::from(ox_number(ast, kind as u8 as f64, SPAN))],
        false,
        ast,
    );
    oxc_ast::ast::Statement::new_expression_statement(SPAN, call, ast)
}

/// `try { $dispatcherGuard(<before>); <stmts> } finally { $dispatcherGuard(<after>); }`
///
/// Matches TS `createHookGuard`.
fn ox_create_hook_guard<'a>(
    ast: &oxc_ast::builder::AstBuilder<'a>,
    guard_name: &str,
    stmts: oxc_allocator::ArenaVec<'a, oxc::Statement<'a>>,
    before: GuardKind,
    after: GuardKind,
) -> oxc::Statement<'a> {
    let guard_name = ox_str(ast, guard_name);
    let mut try_stmts = oxc_allocator::ArenaVec::with_capacity_in(stmts.len() + 1, ast);
    try_stmts.push(ox_dispatcher_guard_stmt(ast, guard_name, before));
    try_stmts.extend(stmts);
    let try_block = oxc_ast::ast::BlockStatement::boxed(SPAN, try_stmts, ast);
    let finalizer = oxc_ast::ast::BlockStatement::boxed(
        SPAN,
        [ox_dispatcher_guard_stmt(ast, guard_name, after)],
        ast,
    );
    oxc_ast::ast::Statement::new_try_statement(SPAN, try_block, None, Some(finalizer), ast)
}

/// Build a call expression for `CallExpression`/`MethodCall`, matching TS
/// `createCallExpression`: with `enableEmitHookGuards` in client mode, hook
/// calls are wrapped in a guarded IIFE:
/// `(function () { try { $dispatcherGuard(2); return <call>; } finally { $dispatcherGuard(3); } })()`
fn ox_create_call_expression<'a>(
    cx: &OxcContext<'a, '_, '_>,
    callee: oxc::Expression<'a>,
    arguments: oxc_allocator::ArenaVec<'a, oxc::Argument<'a>>,
    callee_id: IdentifierId,
    span: Span,
) -> oxc::Expression<'a> {
    let ast = &cx.ast;
    let call_expr =
        oxc_ast::ast::Expression::new_call_expression(span, callee, None, arguments, false, ast);
    // The hook-kind lookup only runs with guards enabled, keeping the default
    // codegen path free of per-call shape probing.
    let Some(guard_name) = cx.env.hook_guard_name.as_deref() else {
        return call_expr;
    };
    if cx.env.output_mode != OutputMode::Client
        || cx.env.get_hook_kind_for_id(callee_id).ok().flatten().is_none()
    {
        return call_expr;
    }
    let return_stmt = oxc_ast::ast::Statement::new_return_statement(SPAN, Some(call_expr), ast);
    let guarded = ox_create_hook_guard(
        ast,
        guard_name,
        oxc_allocator::ArenaVec::from_value_in(return_stmt, ast),
        GuardKind::AllowHook,
        GuardKind::DisallowHook,
    );
    let body = oxc_ast::ast::FunctionBody::boxed(SPAN, [], [guarded], ast);
    let params = oxc_ast::ast::FormalParameters::boxed(
        SPAN,
        oxc_ast::ast::FormalParameterKind::FormalParameter,
        [],
        None,
        ast,
    );
    let iife = oxc_ast::ast::Function::new(
        SPAN,
        oxc::FunctionType::FunctionExpression,
        None::<oxc_ast::ast::BindingIdentifier>,
        false,
        false,
        false,
        None,
        None,
        params,
        None,
        Some(body),
        ast,
    );
    oxc_ast::ast::Expression::new_call_expression(
        SPAN,
        oxc::Expression::FunctionExpression(oxc_allocator::ArenaBox::new_in(iife, ast)),
        None,
        [],
        false,
        ast,
    )
}

// =============================================================================
// Operator conversions (HIR -> oxc)
// =============================================================================

fn ox_convert_unary_operator(op: &crate::react_compiler_hir::UnaryOperator) -> oxc::UnaryOperator {
    use crate::react_compiler_hir::UnaryOperator as Hir;
    use oxc::UnaryOperator as Ox;
    match op {
        Hir::Minus => Ox::UnaryNegation,
        Hir::Plus => Ox::UnaryPlus,
        Hir::Not => Ox::LogicalNot,
        Hir::BitwiseNot => Ox::BitwiseNot,
        Hir::TypeOf => Ox::Typeof,
        Hir::Void => Ox::Void,
    }
}

// =============================================================================
// Primitive / literal helpers (oxc)
// =============================================================================

fn ox_codegen_primitive_value<'a>(
    ast: &oxc_ast::builder::AstBuilder<'a>,
    value: &PrimitiveValue,
    span: Span,
) -> oxc::Expression<'a> {
    match value {
        PrimitiveValue::Number(n) => {
            let f = n.value();
            if f.is_nan() {
                // `NaN` can be shadowed by a local binding.
                oxc_ast::ast::Expression::new_binary_expression(
                    span,
                    ox_number(ast, 0.0, span),
                    oxc::BinaryOperator::Division,
                    ox_number(ast, 0.0, span),
                    ast,
                )
            } else if f.is_infinite() {
                if f > 0.0 {
                    oxc_ast::ast::Expression::new_identifier(span, "Infinity", ast)
                } else {
                    oxc_ast::ast::Expression::new_unary_expression(
                        span,
                        oxc::UnaryOperator::UnaryNegation,
                        oxc_ast::ast::Expression::new_identifier(span, "Infinity", ast),
                        ast,
                    )
                }
            } else if f < 0.0 {
                oxc_ast::ast::Expression::new_unary_expression(
                    span,
                    oxc::UnaryOperator::UnaryNegation,
                    ox_number(ast, -f, span),
                    ast,
                )
            } else {
                ox_number(ast, f, span)
            }
        }
        PrimitiveValue::Boolean(b) => oxc_ast::ast::Expression::new_boolean_literal(span, *b, ast),
        PrimitiveValue::String(s) => oxc_ast::ast::Expression::new_string_literal(
            span,
            s.clone_in(ast.allocator()),
            None,
            ast,
        ),
        PrimitiveValue::BigInt { value, raw } => oxc_ast::ast::Expression::new_big_int_literal(
            span,
            ox_str(ast, value.as_str()),
            raw.as_ref().map(|r| oxc_str::Str::from(ox_str(ast, r.as_str()))),
            ast,
        ),
        PrimitiveValue::Null => oxc_ast::ast::Expression::new_null_literal(span, ast),
        PrimitiveValue::Undefined => {
            oxc_ast::ast::Expression::new_identifier(span, "undefined", ast)
        }
    }
}

fn ox_parse_regexp_flags(flags_str: &str) -> oxc::RegExpFlags {
    let mut flags = oxc::RegExpFlags::empty();
    for c in flags_str.chars() {
        // Unknown flag chars are ignored (oxc's `TryFrom` returns `Err` for them).
        if let Ok(flag) = oxc::RegExpFlags::try_from(c) {
            flags |= flag;
        }
    }
    flags
}

struct StackFmtBuf {
    buf: [u8; 64],
    len: usize,
}

impl StackFmtBuf {
    #[inline]
    fn new() -> Self {
        Self { buf: [0u8; 64], len: 0 }
    }

    #[inline]
    fn as_bytes(&self) -> &[u8] {
        &self.buf[..self.len]
    }
}

impl std::fmt::Write for StackFmtBuf {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        let bytes = s.as_bytes();
        let avail = self.buf.len().saturating_sub(self.len);
        let n = bytes.len().min(avail);
        self.buf[self.len..self.len + n].copy_from_slice(&bytes[..n]);
        self.len += n;
        Ok(())
    }
}

fn ox_codegen_label<'a>(ast: &oxc_ast::builder::AstBuilder<'a>, id: BlockId) -> &'a str {
    let mut sb = oxc_allocator::StringBuilder::new_in(ast.allocator());
    let _ = write!(sb, "bb{}", id.index());
    sb.into_str()
}

fn get_instruction_value<'x, 'a>(
    reactive_value: &'x ReactiveValue<'a>,
) -> Result<&'x InstructionValue<'a>, OxcDiagnostic> {
    match reactive_value {
        ReactiveValue::Instruction(iv) => Ok(iv),
        _ => Err(diagnostics::invariant_expected_base_instruction_value(None)),
    }
}

enum DepKeyChunk<'a> {
    Borrowed(&'a [u8]),
    Inline(u8, u8),
}

/// Zero-allocation byte iterator yielding the exact same UTF-8 byte sequence as
/// `parts.join(".")` for a `ReactiveScopeDependency`.
struct DepKeyBytes<'a> {
    path: &'a [crate::react_compiler_hir::DependencyPathEntry<'a>],
    path_idx: usize,
    pending_prefix: Option<u8>,
    chunk: DepKeyChunk<'a>,
    buf: [u8; 64],
}

impl<'a> DepKeyBytes<'a> {
    fn new(
        dep: &'a crate::react_compiler_hir::ReactiveScopeDependency<'a>,
        env: &'a Environment<'a>,
    ) -> Self {
        let ident = &env.identifiers[dep.identifier];
        let mut buf = [0u8; 64];
        let chunk = match ident.name {
            Some(name) => DepKeyChunk::Borrowed(name.value().as_bytes()),
            None => {
                let mut fmt_buf = StackFmtBuf::new();
                let _ = write!(fmt_buf, "_t{}", dep.identifier.index());
                let len = fmt_buf.len;
                buf[..len].copy_from_slice(fmt_buf.as_bytes());
                DepKeyChunk::Inline(0, len as u8)
            }
        };
        Self { path: &dep.path, path_idx: 0, pending_prefix: None, chunk, buf }
    }
}

impl Iterator for DepKeyBytes<'_> {
    type Item = u8;

    #[inline]
    fn next(&mut self) -> Option<u8> {
        if let Some(prefix) = self.pending_prefix.take() {
            return Some(prefix);
        }
        match &mut self.chunk {
            DepKeyChunk::Borrowed(slice) if !slice.is_empty() => {
                let b = slice[0];
                *slice = &slice[1..];
                return Some(b);
            }
            DepKeyChunk::Inline(pos, end) if *pos < *end => {
                let b = self.buf[*pos as usize];
                *pos += 1;
                return Some(b);
            }
            _ => {}
        }
        if self.path_idx < self.path.len() {
            let entry = &self.path[self.path_idx];
            self.path_idx += 1;
            self.pending_prefix = entry.optional.then_some(b'?');
            self.chunk = match &entry.property {
                PropertyLiteral::String(s) => DepKeyChunk::Borrowed(s.as_bytes()),
                PropertyLiteral::Number(n) => {
                    let mut fmt_buf = StackFmtBuf::new();
                    let _ = write!(fmt_buf, "{n}");
                    let len = fmt_buf.len;
                    self.buf[..len].copy_from_slice(fmt_buf.as_bytes());
                    DepKeyChunk::Inline(0, len as u8)
                }
            };
            return Some(b'.');
        }
        None
    }
}

fn compare_scope_dependency(
    a: &crate::react_compiler_hir::ReactiveScopeDependency,
    b: &crate::react_compiler_hir::ReactiveScopeDependency,
    env: &Environment,
) -> std::cmp::Ordering {
    DepKeyBytes::new(a, env).cmp(DepKeyBytes::new(b, env))
}

fn compare_scope_declaration(
    a: &crate::react_compiler_hir::ReactiveScopeDeclaration,
    b: &crate::react_compiler_hir::ReactiveScopeDeclaration,
    env: &Environment,
) -> std::cmp::Ordering {
    match (env.identifiers[a.identifier].name, env.identifiers[b.identifier].name) {
        (Some(an), Some(bn)) => an.value().cmp(bn.value()),
        (an, bn) => {
            let mut a_buf = StackFmtBuf::new();
            let a_bytes = match an {
                Some(n) => n.value().as_bytes(),
                None => {
                    let _ = write!(a_buf, "_t{}", a.identifier.index());
                    a_buf.as_bytes()
                }
            };
            let mut b_buf = StackFmtBuf::new();
            let b_bytes = match bn {
                Some(n) => n.value().as_bytes(),
                None => {
                    let _ = write!(b_buf, "_t{}", b.identifier.index());
                    b_buf.as_bytes()
                }
            };
            a_bytes.cmp(b_bytes)
        }
    }
}
