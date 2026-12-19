// Copyright (c) Meta Platforms, Inc. and affiliates.
//
// This source code is licensed under the MIT license found in the
// LICENSE file in the root directory of this source tree.

//! Compilation pipeline for a single function.
//!
//! Analogous to TS `Pipeline.ts` (`compileFn` → `run` → `runWithEnvironment`).
//! Currently runs BuildHIR (lowering) and PruneMaybeThrows.

use oxc_allocator::Allocator;

use super::{compile_result::FunctionCompile, imports::ProgramContext};
use crate::{
    diagnostics::{self, Diagnostics},
    options::CompilerOutputMode,
    react_compiler_hir::{
        HirFunction, InstructionValue, ReactFunctionType, assert_consistent_identifiers,
        assert_terminal_preds_exist, assert_terminal_successors_exist, assert_valid_block_nesting,
        environment::{
            CompiledEnvironmentTemplate, CompilerWorkspace, Environment, EnvironmentBuffers,
            OutputMode,
        },
        environment_config::ExhaustiveEffectDepsMode,
    },
    react_compiler_inference::{
        align_method_call_scopes, align_object_method_scopes,
        align_reactive_scopes_to_block_scopes_hir, analyse_functions,
        build_reactive_scope_terminals_hir, flatten_reactive_loops_hir,
        flatten_scopes_with_hooks_or_use_hir, infer_mutation_aliasing_effects,
        infer_mutation_aliasing_ranges, infer_reactive_places, infer_reactive_scope_variables,
        memoize_fbt_and_macro_operands_in_same_scope, merge_overlapping_reactive_scopes_hir,
        propagate_scope_dependencies_hir,
    },
    react_compiler_lowering::{FunctionNode, lower},
    react_compiler_optimization::{
        constant_propagation, dead_code_elimination, drop_manual_memoization,
        hoist_jsx_prop_literals, inline_immediately_invoked_function_expressions,
        merge_consecutive_blocks::merge_consecutive_blocks, name_anonymous_functions,
        optimize_for_ssr, optimize_props_method_calls, outline_functions, outline_jsx,
        prune_maybe_throws, prune_unused_labels_hir,
    },
    react_compiler_reactive_scopes::{
        assert_scope_instructions_within_scopes, assert_well_formed_break_targets,
        build_reactive_function, codegen_function, extract_scope_declarations_from_destructuring,
        merge_reactive_scopes_that_invalidate_together, promote_used_temporaries,
        propagate_early_returns, prune_always_invalidating_scopes, prune_hoisted_contexts,
        prune_non_escaping_scopes, prune_non_reactive_dependencies, prune_unused_labels,
        prune_unused_lvalues, prune_unused_scopes, rename_variables, stabilize_block_ids,
    },
    react_compiler_ssa::{
        eliminate_redundant_phi, enter_ssa, rewrite_instruction_kinds_based_on_reassignment,
    },
    react_compiler_typeinference::infer_types,
    react_compiler_validation::{
        validate_context_variable_lvalues, validate_exhaustive_dependencies,
        validate_exhaustive_dependencies::validate_exhaustive_effect_dependencies_for_lint,
        validate_hooks_usage, validate_locals_not_reassigned_after_render,
        validate_no_capitalized_calls, validate_no_derived_computations_in_effects,
        validate_no_derived_computations_in_effects_exp,
        validate_no_freezing_known_mutable_functions, validate_no_jsx_in_try_statement,
        validate_no_ref_access_in_render, validate_no_set_state_in_effects,
        validate_no_set_state_in_render, validate_preserved_manual_memoization,
        validate_static_components, validate_use_memo,
    },
    scope::*,
};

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
    let result = result.map_err(|errors| {
        // Some passes both record and return the same diagnostic.
        if let [error] = errors.as_slice()
            && env.errors.last() == Some(error)
        {
            env.errors.pop();
        }
        env.errors.extend(errors);
        env.take_errors()
    });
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

    prune_maybe_throws(&mut hir, env)?;

    validate_context_variable_lvalues(&hir, env)?;

    let void_memo_errors = validate_use_memo(&hir, env);
    log_errors_as_events(&void_memo_errors, context);

    drop_manual_memoization(&mut hir, env)?;

    inline_immediately_invoked_function_expressions(&mut hir, env)?;

    merge_consecutive_blocks(&mut hir, &mut env.functions, env.allocator)?;

    if cfg!(debug_assertions) {
        assert_consistent_identifiers(&hir, &env.identifiers)?;
        assert_terminal_successors_exist(&hir)?;
    }

    enter_ssa(&mut hir, env)?;

    eliminate_redundant_phi(&mut hir, env);

    if cfg!(debug_assertions) {
        assert_consistent_identifiers(&hir, &env.identifiers)?;
    }

    constant_propagation(&mut hir, env)?;

    infer_types(&mut hir, env)?;

    if env.enable_validations() {
        if env.config.validate_hooks_usage {
            validate_hooks_usage(&hir, env)?;
        }

        if env.config.validate_no_capitalized_calls.is_some() {
            validate_no_capitalized_calls(&hir, env)?;
        }
    }

    optimize_props_method_calls(&mut hir, env);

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

    analyse_functions(&mut hir, env, &mut |_inner_func, _inner_env| {})?;

    if env.has_invariant_errors() {
        return Err(env.take_invariant_errors());
    }

    infer_mutation_aliasing_effects(&mut hir, env, false)?;

    if env.output_mode == OutputMode::Ssr {
        optimize_for_ssr(&mut hir, env);
    }

    dead_code_elimination(&mut hir, env);

    prune_maybe_throws(&mut hir, env)?;

    infer_mutation_aliasing_ranges(&mut hir, env, false)?;

    if env.enable_validations() {
        validate_locals_not_reassigned_after_render(&hir, env);

        if env.config.validate_ref_access_during_render {
            validate_no_ref_access_in_render(&hir, env);
        }

        if env.config.validate_no_set_state_in_render {
            validate_no_set_state_in_render(&hir, env)?;
        }

        if env.config.validate_no_derived_computations_in_effects_exp {
            let errors = validate_no_derived_computations_in_effects_exp(&hir, env)?;
            log_errors_as_events(&errors, context);
        } else if env.config.validate_no_derived_computations_in_effects {
            validate_no_derived_computations_in_effects(&hir, env)?;
        }

        if env.config.validate_no_set_state_in_effects {
            let errors = validate_no_set_state_in_effects(&hir, env)?;
            log_errors_as_events(&errors, context);
        }

        if env.config.validate_no_jsx_in_try_statements {
            let errors = validate_no_jsx_in_try_statement(&hir, &env.functions);
            log_errors_as_events(&errors, context);
        }

        validate_no_freezing_known_mutable_functions(&hir, env);
    }

    // Lint does not emit a rewrite. Without useMemo/useCallback there is no
    // manual memoization to validate, so callers that do not need `Todo` and
    // `Invariant` diagnostics can skip the reactive-scope passes below, which
    // only report those. Reactive places are still inferred when an effect hook
    // call needs its dependencies checked.
    if !EMIT
        && env.output_mode == OutputMode::Lint
        && context.opts.lint_skip_reactive_scope_passes
        && !has_start_memoize(&hir)
    {
        if env.enable_validations() {
            if env.config.validate_static_components {
                let errors = validate_static_components(&hir, &env.functions);
                log_errors_as_events(&errors, context);
            }
            if env.config.validate_exhaustive_effect_dependencies != ExhaustiveEffectDepsMode::Off {
                validate_exhaustive_effect_dependencies_for_lint(&mut hir, env)?;
            }
        }
        return finish_lint_fn(env);
    }

    infer_reactive_places(&mut hir, env)?;

    if env.enable_validations()
        && (env.config.validate_exhaustive_memoization_dependencies
            || env.config.validate_exhaustive_effect_dependencies != ExhaustiveEffectDepsMode::Off)
    {
        validate_exhaustive_dependencies(&mut hir, env)?;
    }

    rewrite_instruction_kinds_based_on_reassignment(&mut hir, env)?;

    if env.enable_validations() && env.config.validate_static_components {
        let errors = validate_static_components(&hir, &env.functions);
        log_errors_as_events(&errors, context);
    }

    if env.enable_memoization() {
        // Unlike the TS implementation, hoist pure outer-scope object and array
        // literals passed as JSX props out of nested functions into their enclosing
        // function so reactive scopes can memoize them (e.g., inline Context values
        // inside render helper functions).
        if EMIT {
            hoist_jsx_prop_literals(&mut hir, env, &context.opts);
        }
        infer_reactive_scope_variables(&mut hir, env)?;
    }

    let fbt_operands = memoize_fbt_and_macro_operands_in_same_scope(&hir, env);

    if env.config.enable_jsx_outlining {
        outline_jsx(&mut hir, env, scope);
    }

    if env.config.enable_name_anonymous_functions {
        name_anonymous_functions(&mut hir, env);
    }

    if env.config.enable_function_outlining {
        outline_functions(&mut hir, env, scope, &fbt_operands, &context.opts)?;
    }

    let has_scopes = !env.scopes.is_empty();
    if has_scopes {
        align_method_call_scopes(&mut hir, env);
    }

    align_object_method_scopes(&mut hir, env);

    prune_unused_labels_hir(&mut hir);

    if has_scopes && hir.body.blocks.len() > 1 {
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

    if has_scopes {
        flatten_reactive_loops_hir(&mut hir);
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

    assert_well_formed_break_targets(&reactive_fn, env);

    prune_unused_labels(&mut reactive_fn, env)?;

    if cfg!(debug_assertions) {
        assert_scope_instructions_within_scopes(&reactive_fn, env)?;
    }

    if has_scopes {
        prune_non_escaping_scopes(&mut reactive_fn, env)?;
        prune_non_reactive_dependencies(&mut reactive_fn, env);
        prune_unused_scopes(&mut reactive_fn, env)?;
        if env.scopes.len() > 1 {
            merge_reactive_scopes_that_invalidate_together(&mut reactive_fn, env)?;
        }
        prune_always_invalidating_scopes(&mut reactive_fn, env)?;
        propagate_early_returns(&mut reactive_fn, env);
    }

    prune_unused_lvalues(&mut reactive_fn, env);

    promote_used_temporaries(&mut reactive_fn, env);

    if has_scopes {
        extract_scope_declarations_from_destructuring(&mut reactive_fn, env)?;
    }

    stabilize_block_ids(&mut reactive_fn, env);

    let unique_identifiers = rename_variables(&mut reactive_fn, env);

    if EMIT {
        for name in &unique_identifiers {
            if !env.has_uid_known_name(name.as_str()) {
                context.add_new_reference_str(name.as_str());
            }
        }
    }

    prune_hoisted_contexts(&mut reactive_fn, env)?;

    if env.config.enable_preserve_existing_memoization_guarantees
        || env.config.validate_preserve_existing_memoization_guarantees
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
    context.diagnostics.extend(errors.iter().cloned().map(diagnostics::FileDiagnostic::React));
}

fn has_start_memoize(hir: &HirFunction<'_>) -> bool {
    hir.instructions
        .iter()
        .any(|instruction| matches!(instruction.value, InstructionValue::StartMemoize { .. }))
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
