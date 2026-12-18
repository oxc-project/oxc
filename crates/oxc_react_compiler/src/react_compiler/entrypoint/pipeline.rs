// Copyright (c) Meta Platforms, Inc. and affiliates.
//
// This source code is licensed under the MIT license found in the
// LICENSE file in the root directory of this source tree.

//! Compilation pipeline for a single function.
//!
//! Analogous to TS `Pipeline.ts` (`compileFn` → `run` → `runWithEnvironment`).
//! Currently runs BuildHIR (lowering) and PruneMaybeThrows.

use oxc_allocator::Allocator;
use oxc_diagnostics::Diagnostics;
use rustc_hash::FxHashSet;

use crate::diagnostics;
use crate::react_compiler_hir::environment::{
    CompiledEnvironmentTemplate, CompilerWorkspace, Environment, EnvironmentBuffers, OutputMode,
};
use crate::react_compiler_hir::environment_config::ExhaustiveEffectDepsMode;
use crate::react_compiler_hir::{
    HirFeatures, HirFunction, InstructionValue, ReactFunctionType, RfFeatures, TypeFeatures,
    assert_consistent_identifiers, assert_terminal_preds_exist, assert_terminal_successors_exist,
    assert_valid_block_nesting, is_use_effect_hook_type, is_use_insertion_effect_hook_type,
    is_use_layout_effect_hook_type,
};
use crate::react_compiler_inference::align_method_call_scopes;
use crate::react_compiler_inference::align_object_method_scopes;
use crate::react_compiler_inference::align_reactive_scopes_to_block_scopes_hir;
use crate::react_compiler_inference::analyse_functions;
use crate::react_compiler_inference::build_reactive_scope_terminals_hir;
use crate::react_compiler_inference::flatten_reactive_loops_hir;
use crate::react_compiler_inference::flatten_scopes_with_hooks_or_use_hir;
use crate::react_compiler_inference::infer_mutation_aliasing_effects;
use crate::react_compiler_inference::infer_mutation_aliasing_ranges;
use crate::react_compiler_inference::infer_reactive_places;
use crate::react_compiler_inference::infer_reactive_scope_variables;
use crate::react_compiler_inference::memoize_fbt_and_macro_operands_in_same_scope;
use crate::react_compiler_inference::merge_overlapping_reactive_scopes_hir;
use crate::react_compiler_inference::propagate_scope_dependencies_hir;
use crate::react_compiler_lowering::FunctionNode;
use crate::react_compiler_lowering::lower;
use crate::react_compiler_optimization::constant_propagation;
use crate::react_compiler_optimization::dead_code_elimination;
use crate::react_compiler_optimization::drop_manual_memoization;
use crate::react_compiler_optimization::hoist_jsx_prop_literals;
use crate::react_compiler_optimization::inline_immediately_invoked_function_expressions;
use crate::react_compiler_optimization::merge_consecutive_blocks::merge_consecutive_blocks;
use crate::react_compiler_optimization::name_anonymous_functions;
use crate::react_compiler_optimization::optimize_for_ssr;
use crate::react_compiler_optimization::optimize_props_method_calls;
use crate::react_compiler_optimization::outline_functions;
use crate::react_compiler_optimization::outline_jsx;
use crate::react_compiler_optimization::prune_maybe_throws;
use crate::react_compiler_optimization::prune_unused_labels_hir;
use crate::react_compiler_reactive_scopes::assert_scope_instructions_within_scopes;
use crate::react_compiler_reactive_scopes::assert_well_formed_break_targets;
use crate::react_compiler_reactive_scopes::build_reactive_function;
use crate::react_compiler_reactive_scopes::codegen_function;
use crate::react_compiler_reactive_scopes::extract_scope_declarations_from_destructuring;
use crate::react_compiler_reactive_scopes::merge_reactive_scopes_that_invalidate_together;
use crate::react_compiler_reactive_scopes::promote_used_temporaries;
use crate::react_compiler_reactive_scopes::propagate_early_returns;
use crate::react_compiler_reactive_scopes::prune_always_invalidating_scopes;
use crate::react_compiler_reactive_scopes::prune_hoisted_contexts;
use crate::react_compiler_reactive_scopes::prune_non_escaping_scopes;
use crate::react_compiler_reactive_scopes::prune_non_reactive_dependencies;
use crate::react_compiler_reactive_scopes::prune_unused_labels;
use crate::react_compiler_reactive_scopes::prune_unused_lvalues;
use crate::react_compiler_reactive_scopes::prune_unused_scopes;
use crate::react_compiler_reactive_scopes::rename_variables;
use crate::react_compiler_reactive_scopes::stabilize_block_ids;
use crate::react_compiler_ssa::eliminate_redundant_phi;
use crate::react_compiler_ssa::enter_ssa;
use crate::react_compiler_ssa::rewrite_instruction_kinds_based_on_reassignment;
use crate::react_compiler_typeinference::infer_types;
use crate::react_compiler_validation::validate_context_variable_lvalues;
use crate::react_compiler_validation::validate_exhaustive_dependencies;
use crate::react_compiler_validation::validate_hooks_usage;
use crate::react_compiler_validation::validate_locals_not_reassigned_after_render;
use crate::react_compiler_validation::validate_no_capitalized_calls;
use crate::react_compiler_validation::validate_no_derived_computations_in_effects;
use crate::react_compiler_validation::validate_no_derived_computations_in_effects_exp;
use crate::react_compiler_validation::validate_no_freezing_known_mutable_functions;
use crate::react_compiler_validation::validate_no_jsx_in_try_statement;
use crate::react_compiler_validation::validate_no_ref_access_in_render;
use crate::react_compiler_validation::validate_no_set_state_in_effects;
use crate::react_compiler_validation::validate_no_set_state_in_render;
use crate::react_compiler_validation::validate_preserved_manual_memoization;
use crate::react_compiler_validation::validate_static_components;
use crate::react_compiler_validation::validate_use_memo;
use crate::scope::*;

use super::compile_result::FunctionCompile;
use super::imports::ProgramContext;
use crate::options::CompilerOutputMode;

struct ScratchResetGuard<'w>(&'w mut CompilerWorkspace);

impl Drop for ScratchResetGuard<'_> {
    fn drop(&mut self) {
        self.0.reset_scratch();
    }
}

/// Run the compilation pipeline on a single function.
///
/// Ephemeral HIR and `ReactiveFunction` allocations live in `workspace`'s
/// resettable scratch arena (reset before returning), so only surviving
/// emitted AST nodes are allocated in `ast.allocator()` (and 0 bytes in lint mode).
///
/// On failure, returns the diagnostics of the failed compilation attempt.
#[allow(clippy::too_many_arguments)]
pub fn compile_fn<'a, const EMIT: bool>(
    ast: &oxc_ast::builder::AstBuilder<'a>,
    func: &FunctionNode<'_, 'a>,
    scope: &ScopeResolver<'_>,
    fn_type: ReactFunctionType,
    mode: CompilerOutputMode,
    template: &CompiledEnvironmentTemplate<'_>,
    context: &mut ProgramContext<'a>,
    workspace: &mut CompilerWorkspace,
) -> Result<FunctionCompile<'a>, Diagnostics> {
    let guard = ScratchResetGuard(workspace);
    let (scratch, env_buffers) = guard.0.split_parts();
    compile_fn_in_scratch::<EMIT>(
        ast,
        func,
        scope,
        fn_type,
        mode,
        template,
        context,
        scratch,
        env_buffers,
    )
}

#[allow(clippy::too_many_arguments)]
fn compile_fn_in_scratch<'a: 'ir, 'tpl: 'ir, 'ir, const EMIT: bool>(
    ast: &oxc_ast::builder::AstBuilder<'a>,
    func: &FunctionNode<'_, 'a>,
    scope: &ScopeResolver<'_>,
    fn_type: ReactFunctionType,
    mode: CompilerOutputMode,
    template: &CompiledEnvironmentTemplate<'tpl>,
    context: &mut ProgramContext<'a>,
    scratch: &'ir Allocator,
    env_buffers: &mut EnvironmentBuffers,
) -> Result<FunctionCompile<'a>, Diagnostics> {
    let mut env = Environment::from_template_and_buffers(scratch, template, env_buffers);
    env.fn_type = fn_type;
    env.output_mode = match mode {
        CompilerOutputMode::Ssr => OutputMode::Ssr,
        CompilerOutputMode::Client => OutputMode::Client,
        CompilerOutputMode::Lint => OutputMode::Lint,
    };
    env.instrument_fn_name = context.instrument_fn_name;
    env.instrument_gating_name = context.instrument_gating_name;
    env.hook_guard_name = context.hook_guard_name;
    env.memo_cache_name = context.memo_cache_name;
    if EMIT {
        env.set_uid_table(context.take_uid_table());
    }

    let result = run_compile_fn::<EMIT>(ast, func, scope, context, &mut env);
    if EMIT && let Some(table) = env.take_uid_table() {
        context.put_uid_table(table);
    }
    env.recycle_buffers(env_buffers);
    result
}

fn run_compile_fn<'a: 'ir, 'ir, const EMIT: bool>(
    ast: &oxc_ast::builder::AstBuilder<'a>,
    func: &FunctionNode<'_, 'a>,
    scope: &ScopeResolver<'_>,
    context: &mut ProgramContext<'a>,
    env: &mut Environment<'ir>,
) -> Result<FunctionCompile<'a>, Diagnostics> {
    let mut hir = lower(func, scope, env)?;

    // Check for Invariant errors after lowering, before logging HIR.
    // In TS, Invariant errors throw from recordError(), aborting lower() before
    // the HIR entry is logged. The thrown error contains ONLY the Invariant error,
    // not other recorded (non-Invariant) errors.
    if env.has_invariant_errors() {
        return Err(env.take_invariant_errors());
    }

    // Lowering flags syntax whose semantics are not yet preserved by a rewrite.
    // Keep the source without a diagnostic so other functions still compile.
    // A rewrite bailout must not suppress read-only lint validation.
    if let Some(reason) = env.skip_compilation_reason
        && env.output_mode != OutputMode::Lint
    {
        return Ok(FunctionCompile::Skipped(reason));
    }

    if env.all_fn_features.contains(HirFeatures::HAS_MAYBE_THROW) {
        prune_maybe_throws(&mut hir, env)?;
    }

    if env.all_fn_features.contains(HirFeatures::HAS_CONTEXT_VARS) {
        validate_context_variable_lvalues(&hir, env)?;
    }

    if env.all_fn_features.contains(HirFeatures::HAS_MANUAL_MEMO) {
        let void_memo_errors = validate_use_memo(&hir, env);
        log_errors_as_events(&void_memo_errors, context);
    }

    if hir.features.contains(HirFeatures::HAS_MANUAL_MEMO) {
        drop_manual_memoization(&mut hir, env)?;
    }

    if hir.features.contains(HirFeatures::HAS_FUNC_EXPR)
        && hir.features.contains(HirFeatures::HAS_CALL)
    {
        inline_immediately_invoked_function_expressions(&mut hir, env)?;
    }

    if env.all_fn_features.contains(HirFeatures::HAS_MULTI_BLOCK) {
        merge_consecutive_blocks(&mut hir, &mut env.functions, env.allocator)?;
    }

    if cfg!(debug_assertions) {
        assert_consistent_identifiers(&hir, &env.identifiers)?;
        assert_terminal_successors_exist(&hir)?;
    }

    enter_ssa(&mut hir, env)?;

    if env.all_fn_features.contains(HirFeatures::HAS_PHIS) {
        eliminate_redundant_phi(&mut hir, env);
    }

    if cfg!(debug_assertions) {
        assert_consistent_identifiers(&hir, &env.identifiers)?;
    }

    constant_propagation(&mut hir, env)?;

    infer_types(&mut hir, env)?;
    let type_features = TypeFeatures::scan(env);

    if env.enable_validations() {
        if env.config.validate_hooks_usage
            && (type_features.contains(TypeFeatures::HAS_HOOK_OR_USE_TYPE)
                || env.all_fn_features.contains(HirFeatures::HAS_HOOK_NAME))
        {
            validate_hooks_usage(&hir, env)?;
        }

        if env.config.validate_no_capitalized_calls.is_some()
            && hir.features.contains(HirFeatures::HAS_CALL)
        {
            validate_no_capitalized_calls(&hir, env)?;
        }
    }

    if hir.features.contains(HirFeatures::HAS_METHOD_CALL)
        && type_features.contains(TypeFeatures::HAS_PROPS_TYPE)
    {
        optimize_props_method_calls(&mut hir, env);
    }

    // Async function components are Server Components: they render once per
    // request and never re-render, so `Date.now()` / `Math.random()` are not a
    // purity hazard. Nested functions are analysed with this same config, which
    // covers callbacks that run during that render. Async hooks are not
    // components and stay checked. The upstream React Compiler does not
    // special-case this (facebook/react#34834).
    if hir.is_async
        && env.fn_type == ReactFunctionType::Component
        && env.config.validate_no_impure_functions_in_render
    {
        env.config.to_mut().validate_no_impure_functions_in_render = false;
    }

    if hir.features.contains(HirFeatures::HAS_NESTED_FN) {
        analyse_functions(&mut hir, env, &mut |_inner_func, _inner_env| {})?;
    }

    if env.has_invariant_errors() {
        return Err(env.take_invariant_errors());
    }

    infer_mutation_aliasing_effects(&mut hir, env, false)?;

    if env.output_mode == OutputMode::Ssr {
        optimize_for_ssr(&mut hir, env);
    }

    dead_code_elimination(&mut hir, env);

    if env.all_fn_features.contains(HirFeatures::HAS_MAYBE_THROW) {
        prune_maybe_throws(&mut hir, env)?;
    }

    infer_mutation_aliasing_ranges(&mut hir, env, false)?;

    if env.enable_validations() {
        if hir.features.contains(HirFeatures::HAS_NESTED_FN)
            && env.nested_fn_features.contains(HirFeatures::HAS_CONTEXT_VARS)
        {
            validate_locals_not_reassigned_after_render(&hir, env);
        }

        if env.config.validate_ref_access_during_render
            && type_features.contains(TypeFeatures::HAS_REF_TYPE)
        {
            validate_no_ref_access_in_render(&hir, env);
        }

        if env.config.validate_no_set_state_in_render
            && type_features.contains(TypeFeatures::HAS_SET_STATE_TYPE)
        {
            validate_no_set_state_in_render(&hir, env)?;
        }

        if type_features.contains(TypeFeatures::HAS_EFFECT_HOOK_TYPE) {
            if env.config.validate_no_derived_computations_in_effects_exp
                && env.output_mode == OutputMode::Lint
            {
                let errors = validate_no_derived_computations_in_effects_exp(&hir, env)?;
                log_errors_as_events(&errors, context);
            } else if env.config.validate_no_derived_computations_in_effects {
                validate_no_derived_computations_in_effects(&hir, env)?;
            }

            if env.config.validate_no_set_state_in_effects
                && env.output_mode == OutputMode::Lint
                && type_features.contains(TypeFeatures::HAS_SET_STATE_TYPE)
            {
                let errors = validate_no_set_state_in_effects(&hir, env)?;
                log_errors_as_events(&errors, context);
            }
        }

        if env.config.validate_no_jsx_in_try_statements
            && env.output_mode == OutputMode::Lint
            && env.all_fn_features.contains(HirFeatures::HAS_TRY)
            && env.all_fn_features.contains(HirFeatures::HAS_JSX)
        {
            let errors = validate_no_jsx_in_try_statement(&hir, &env.functions);
            log_errors_as_events(&errors, context);
        }

        if hir.features.contains(HirFeatures::HAS_FUNC_EXPR) && env.has_mutable_nested_fn {
            validate_no_freezing_known_mutable_functions(&hir, env);
        }
    }

    // Lint does not emit a rewrite. Without useMemo/useCallback there is no
    // manual memoization to validate, so callers that do not need `Todo` and
    // `Invariant` diagnostics can skip the reactive-scope passes below, which
    // only report those. Reactive places are still inferred when an effect hook
    // call needs its dependencies checked.
    if !EMIT
        && env.output_mode == OutputMode::Lint
        && context.opts.lint_skip_reactive_scope_passes
        && !hir.features.contains(HirFeatures::HAS_START_MEMOIZE)
    {
        if env.enable_validations() {
            if env.config.validate_static_components
                && env.all_fn_features.contains(HirFeatures::HAS_JSX)
            {
                let errors = validate_static_components(&hir, &env.functions);
                log_errors_as_events(&errors, context);
            }
            if env.config.validate_exhaustive_effect_dependencies != ExhaustiveEffectDepsMode::Off
                && type_features.contains(TypeFeatures::HAS_EFFECT_HOOK_TYPE)
                && calls_effect_hook(&hir, env)
            {
                infer_reactive_places(&mut hir, env)?;
                validate_exhaustive_dependencies(&mut hir, env)?;
            }
        }
        return finish_lint_fn(env);
    }

    infer_reactive_places(&mut hir, env)?;

    if env.enable_validations()
        && ((env.config.validate_exhaustive_memoization_dependencies
            && hir.features.contains(HirFeatures::HAS_START_MEMOIZE))
            || (env.config.validate_exhaustive_effect_dependencies
                != ExhaustiveEffectDepsMode::Off
                && type_features.contains(TypeFeatures::HAS_EFFECT_HOOK_TYPE)))
    {
        validate_exhaustive_dependencies(&mut hir, env)?;
    }

    rewrite_instruction_kinds_based_on_reassignment(&mut hir, env)?;

    if env.enable_validations()
        && env.config.validate_static_components
        && env.output_mode == OutputMode::Lint
        && env.all_fn_features.contains(HirFeatures::HAS_JSX)
    {
        let errors = validate_static_components(&hir, &env.functions);
        log_errors_as_events(&errors, context);
    }

    if env.enable_memoization() {
        // Unlike the TS implementation, hoist pure outer-scope object and array
        // literals passed as JSX props out of nested functions into their enclosing
        // function so reactive scopes can memoize them (e.g., inline Context values
        // inside render helper functions).
        if EMIT
            && hir.features.contains(HirFeatures::HAS_FUNC_EXPR)
            && env.nested_fn_features.contains(HirFeatures::HAS_JSX)
        {
            hoist_jsx_prop_literals(&mut hir, env, &context.opts);
        }
        infer_reactive_scope_variables(&mut hir, env)?;
    }

    let fbt_operands = if hir.features.contains(HirFeatures::HAS_FBT)
        || env.config.custom_macros.as_ref().is_some_and(|m| !m.is_empty())
    {
        memoize_fbt_and_macro_operands_in_same_scope(&hir, env)
    } else {
        FxHashSet::default()
    };

    if env.config.enable_jsx_outlining && env.all_fn_features.contains(HirFeatures::HAS_JSX) {
        outline_jsx(&mut hir, env, scope);
    }

    if env.config.enable_name_anonymous_functions
        && env.all_fn_features.contains(HirFeatures::HAS_FUNC_EXPR)
    {
        name_anonymous_functions(&mut hir, env);
    }

    if env.config.enable_function_outlining
        && env.all_fn_features.contains(HirFeatures::HAS_FUNC_EXPR)
    {
        outline_functions(&mut hir, env, scope, &fbt_operands, &context.opts)?;
    }

    let has_scopes = !env.scopes.is_empty();
    if has_scopes && env.all_fn_features.contains(HirFeatures::HAS_METHOD_CALL) {
        align_method_call_scopes(&mut hir, env);
    }

    if env.all_fn_features.contains(HirFeatures::HAS_OBJECT_METHOD) {
        align_object_method_scopes(&mut hir, env);
    }

    if hir.features.contains(HirFeatures::HAS_LABELS) {
        prune_unused_labels_hir(&mut hir);
    }

    if has_scopes && hir.features.contains(HirFeatures::HAS_MULTI_BLOCK) {
        align_reactive_scopes_to_block_scopes_hir(&mut hir, env);
    }

    if env.scopes.len() > 1 {
        merge_overlapping_reactive_scopes_hir(&mut hir, env);
    }

    if cfg!(debug_assertions) {
        assert_valid_block_nesting(&hir, env)?;
    }

    if has_scopes {
        build_reactive_scope_terminals_hir(&mut hir, env)?;
    }

    if cfg!(debug_assertions) {
        assert_valid_block_nesting(&hir, env)?;
    }

    if has_scopes && hir.features.contains(HirFeatures::HAS_LOOPS) {
        flatten_reactive_loops_hir(&mut hir);
    }

    if has_scopes
        && (type_features.contains(TypeFeatures::HAS_HOOK_OR_USE_TYPE)
            || env.all_fn_features.contains(HirFeatures::HAS_TAGGED_TEMPLATE))
    {
        flatten_scopes_with_hooks_or_use_hir(&mut hir, env)?;
    }

    if cfg!(debug_assertions) {
        assert_terminal_successors_exist(&hir)?;
        assert_terminal_preds_exist(&hir)?;
    }

    if has_scopes {
        propagate_scope_dependencies_hir(&mut hir, env);
    }

    let mut reactive_fn = build_reactive_function(&hir, env)?;
    let rf_features = reactive_fn.features;

    if rf_features.contains(RfFeatures::HAS_BREAK_OR_CONTINUE) {
        assert_well_formed_break_targets(&reactive_fn, env);
    }

    if rf_features.contains(RfFeatures::HAS_LABELS) {
        prune_unused_labels(&mut reactive_fn, env)?;
    }

    if cfg!(debug_assertions) {
        assert_scope_instructions_within_scopes(&reactive_fn, env)?;
    }

    if rf_features.contains(RfFeatures::HAS_SCOPES) {
        prune_non_escaping_scopes(&mut reactive_fn, env)?;
    }

    if rf_features.contains(RfFeatures::HAS_SCOPES) {
        prune_non_reactive_dependencies(&mut reactive_fn, env);
    }

    if rf_features.contains(RfFeatures::HAS_SCOPES) {
        prune_unused_scopes(&mut reactive_fn, env)?;
    }

    if rf_features.contains(RfFeatures::HAS_MULTI_SCOPES) {
        merge_reactive_scopes_that_invalidate_together(&mut reactive_fn, env)?;
    }

    if rf_features.contains(RfFeatures::HAS_SCOPES) {
        prune_always_invalidating_scopes(&mut reactive_fn, env)?;
    }

    if rf_features.contains(RfFeatures::HAS_EARLY_RETURNS_IN_SCOPE) {
        propagate_early_returns(&mut reactive_fn, env);
    }

    prune_unused_lvalues(&mut reactive_fn, env);

    promote_used_temporaries(&mut reactive_fn, env);

    if rf_features.contains(RfFeatures::HAS_SCOPES)
        && rf_features.contains(RfFeatures::HAS_DESTRUCTURING)
    {
        extract_scope_declarations_from_destructuring(&mut reactive_fn, env)?;
    }

    if rf_features.contains(RfFeatures::HAS_LABELS)
        || rf_features.contains(RfFeatures::HAS_BREAK_OR_CONTINUE)
        || rf_features.contains(RfFeatures::HAS_EARLY_RETURNS_IN_SCOPE)
    {
        stabilize_block_ids(&mut reactive_fn, env);
    }

    let unique_identifiers = rename_variables(&mut reactive_fn, env);

    if EMIT {
        for name in &unique_identifiers {
            if !env.has_uid_known_name(name.as_str()) {
                context.add_new_reference_str(name.as_str());
            }
        }
    }

    if rf_features.contains(RfFeatures::HAS_HOISTED_CTX)
        || (rf_features.contains(RfFeatures::HAS_SCOPES)
            && env.all_fn_features.contains(HirFeatures::HAS_CONTEXT_VARS))
    {
        prune_hoisted_contexts(&mut reactive_fn, env)?;
    }

    if (env.config.enable_preserve_existing_memoization_guarantees
        || env.config.validate_preserve_existing_memoization_guarantees)
        && rf_features.contains(RfFeatures::HAS_START_MEMOIZE)
    {
        validate_preserved_manual_memoization(&reactive_fn, env);
    }

    // NOTE: we intentionally do NOT register the memo cache import here.
    // The local name is reserved up front by `ProgramContext::reserve_memo_cache_name`,
    // and the import itself is registered in `ox_transform_program` only when an applied
    // function uses memo slots. Registering it here would cause a spurious
    // `import { c as _c }` when a function compiles with memo slots but is later
    // discarded (e.g., due to "use no memo" opt-out or errors), while other functions
    // in the same file compile to 0 memo slots.

    // Stage 2 Phase 1: `validate_source_locations` operated on the Babel-shaped
    // codegen result and is disabled while the oxc emission is stubbed. It will be
    // reinstated (or dropped) once the oxc back-end emits real function bodies.

    let output = if EMIT {
        Some(
            codegen_function(
                ast,
                &reactive_fn,
                env,
                scope,
                unique_identifiers,
                fbt_operands,
                &context.opts,
            )
            .map_err(Diagnostics::from)?,
        )
    } else {
        None
    };

    if env.config.throw_unknown_exception_testonly {
        return Err(Diagnostics::from(diagnostics::invariant_unexpected_error()));
    }

    if env.has_errors() {
        return Err(env.take_errors());
    }

    if let Some(reason) = env.skip_compilation_reason {
        return Ok(FunctionCompile::Skipped(reason));
    }
    Ok(output.map_or(FunctionCompile::Analyzed, FunctionCompile::Compiled))
}

/// Push a pass's diagnostics (validation / lint / telemetry path),
/// matching TS `env.logErrors()`. No enclosing-function fallback label.
fn log_errors_as_events(errors: &Diagnostics, context: &mut ProgramContext) {
    context.diagnostics.extend(errors.iter().cloned());
}

/// Whether `hir` calls an effect hook, by type — the calls
/// [`validate_exhaustive_dependencies`] checks. Nested functions are not
/// scanned because the validator does not check effect calls inside them.
fn calls_effect_hook(hir: &HirFunction<'_>, env: &Environment<'_>) -> bool {
    hir.instructions.iter().any(|instruction| {
        let callee = match &instruction.value {
            InstructionValue::CallExpression { callee, .. } => callee,
            InstructionValue::MethodCall { property, .. } => property,
            _ => return false,
        };
        let ty = &env.types[env.identifiers[callee.identifier].type_];
        is_use_effect_hook_type(ty)
            || is_use_layout_effect_hook_type(ty)
            || is_use_insertion_effect_hook_type(ty)
    })
}

fn finish_lint_fn<'a>(env: &mut Environment<'_>) -> Result<FunctionCompile<'a>, Diagnostics> {
    if env.config.throw_unknown_exception_testonly {
        return Err(Diagnostics::from(diagnostics::invariant_unexpected_error()));
    }
    if env.has_errors() {
        return Err(env.take_errors());
    }
    Ok(env.skip_compilation_reason.map_or(FunctionCompile::Analyzed, FunctionCompile::Skipped))
}
