//! Regression tests for the resettable scratch arena and workspace reuse in `oxc_react_compiler`.
//!
//! Uses `Allocator::used_bytes()` on a `std::alloc::System`-backed caller AST arena and
//! deterministic thread-local allocation counters (zero wall-clock timers) to verify:
//! - `lint()` writes 0 bytes into the caller's AST arena across both default and full lint modes.
//! - `compile()` keeps caller AST arena growth bounded to surviving emitted AST nodes rather than
//!   ephemeral HIR / `ReactiveFunction` temporaries.
//! - Repeated multi-component compilations reuse the thread-local scratch workspace without
//!   per-function arena chunk churn or stale state leakage.

use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
    fmt::Write as _,
    sync::{
        Mutex, PoisonError,
        atomic::{AtomicUsize, Ordering},
    },
};

use oxc_allocator::Allocator;
use oxc_codegen::Codegen;
use oxc_parser::Source;
use oxc_react_compiler::{
    CompilationMode, CompileResult, CompilerOutputMode, ExhaustiveEffectDepsMode, PluginOptions,
    compile, lint,
};
use oxc_semantic::SemanticBuilder;
use oxc_span::SourceType;

static SYSTEM: System = System;
static SERIAL_LOCK: Mutex<()> = Mutex::new(());
static ACTIVE_COUNTERS: AtomicUsize = AtomicUsize::new(0);

const LARGE_ALLOC_THRESHOLD: usize = 32 * 1024;

thread_local! {
    static THREAD_COUNTING: Cell<bool> = const { Cell::new(false) };
    static THREAD_LARGE_ALLOC_OPS: Cell<usize> = const { Cell::new(0) };
    static THREAD_PEAK_LIVE_BYTES: Cell<usize> = const { Cell::new(0) };
    static THREAD_LIVE_BYTES: Cell<usize> = const { Cell::new(0) };
}

struct CountingAlloc;

#[global_allocator]
static GLOBAL: CountingAlloc = CountingAlloc;

#[inline]
fn record_alloc(bytes: usize) {
    if ACTIVE_COUNTERS.load(Ordering::Relaxed) != 0 {
        let _ = THREAD_COUNTING.try_with(|active| {
            if active.get() {
                if bytes >= LARGE_ALLOC_THRESHOLD {
                    let _ = THREAD_LARGE_ALLOC_OPS.try_with(|n| n.set(n.get().saturating_add(1)));
                }
                let _ = THREAD_LIVE_BYTES.try_with(|live| {
                    let next = live.get().saturating_add(bytes);
                    live.set(next);
                    let _ = THREAD_PEAK_LIVE_BYTES.try_with(|peak| {
                        if next > peak.get() {
                            peak.set(next);
                        }
                    });
                });
            }
        });
    }
}

#[inline]
fn record_dealloc(bytes: usize) {
    if ACTIVE_COUNTERS.load(Ordering::Relaxed) != 0 {
        let _ = THREAD_COUNTING.try_with(|active| {
            if active.get() {
                let _ =
                    THREAD_LIVE_BYTES.try_with(|live| live.set(live.get().saturating_sub(bytes)));
            }
        });
    }
}

// SAFETY: Every method delegates directly to `std::alloc::System` with identical
// arguments and preconditions; `const`-initialized TLS updates never allocate or unwind.
unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record_alloc(layout.size());
        // SAFETY: Caller upholds `GlobalAlloc::alloc` layout invariants.
        unsafe { SYSTEM.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        record_dealloc(layout.size());
        // SAFETY: Caller upholds `GlobalAlloc::dealloc` layout invariants.
        unsafe { SYSTEM.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        record_dealloc(layout.size());
        record_alloc(new_size);
        // SAFETY: Caller upholds `GlobalAlloc::realloc` layout invariants.
        unsafe { SYSTEM.realloc(ptr, layout, new_size) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        record_alloc(layout.size());
        // SAFETY: Caller upholds `GlobalAlloc::alloc_zeroed` layout invariants.
        unsafe { SYSTEM.alloc_zeroed(layout) }
    }
}

struct CountGuard;

impl CountGuard {
    fn start() -> Self {
        THREAD_LARGE_ALLOC_OPS.with(|n| n.set(0));
        THREAD_LIVE_BYTES.with(|n| n.set(0));
        THREAD_PEAK_LIVE_BYTES.with(|n| n.set(0));
        ACTIVE_COUNTERS.fetch_add(1, Ordering::SeqCst);
        THREAD_COUNTING.with(|active| active.set(true));
        Self
    }

    fn snapshot(&self) -> (usize, usize) {
        (THREAD_LARGE_ALLOC_OPS.with(Cell::get), THREAD_PEAK_LIVE_BYTES.with(Cell::get))
    }
}

impl Drop for CountGuard {
    fn drop(&mut self) {
        THREAD_COUNTING.with(|active| active.set(false));
        ACTIVE_COUNTERS.fetch_sub(1, Ordering::SeqCst);
    }
}

fn gen_multi_component(count: usize) -> String {
    let mut s = String::with_capacity(count * 260);
    for i in 0..count {
        let _ = writeln!(
            s,
            "export function Comp{i}(props: {{ a: number; b: string }}) {{\n\
             \x20 const x = props.a + {i};\n\
             \x20 const y = props.b.trim();\n\
             \x20 const onClick = () => console.log(x, y);\n\
             \x20 return <button onClick={{onClick}}>{{x}}-{{y}}</button>;\n\
             }}"
        );
    }
    s
}

fn lint_options(skip_reactive_scope_passes: bool) -> PluginOptions {
    let mut opts = PluginOptions {
        compilation_mode: CompilationMode::Infer,
        output_mode: Some(CompilerOutputMode::Lint),
        lint_skip_reactive_scope_passes: skip_reactive_scope_passes,
        ..PluginOptions::default()
    };
    opts.environment.validate_hooks_usage = Some(true);
    opts.environment.validate_ref_access_during_render = Some(true);
    opts.environment.validate_no_set_state_in_render = Some(true);
    opts.environment.validate_no_set_state_in_effects = Some(true);
    opts.environment.validate_exhaustive_memoization_dependencies = Some(true);
    opts.environment.validate_exhaustive_effect_dependencies = ExhaustiveEffectDepsMode::All;
    opts
}

fn run_lint_measure_arena(source: &str, opts: PluginOptions) -> (usize, usize) {
    let allocator = Allocator::new_in_parent(&SYSTEM);
    let st = SourceType::tsx().with_module(true);
    let parsed = Source::from_str(source, st, &allocator).parse();
    assert!(parsed.diagnostics.is_empty(), "parse errors: {:?}", parsed.diagnostics);
    let program = parsed.program;
    let sem_ret = SemanticBuilder::new().with_build_nodes(true).build(&program);
    assert!(sem_ret.diagnostics.is_empty(), "semantic errors: {:?}", sem_ret.diagnostics);

    let before = allocator.used_bytes();
    let res = lint(&program, &sem_ret.semantic, &allocator, opts);
    let after = allocator.used_bytes();
    (after.saturating_sub(before), res.diagnostics.len())
}

struct CompileRun {
    code: String,
    arena_delta_bytes: usize,
    large_alloc_ops: usize,
    peak_live_bytes: usize,
}

fn run_compile_measure(source: &str) -> CompileRun {
    let allocator = Allocator::new_in_parent(&SYSTEM);
    let st = SourceType::tsx().with_module(true);
    let parsed = Source::from_str(source, st, &allocator).parse();
    assert!(parsed.diagnostics.is_empty(), "parse errors: {:?}", parsed.diagnostics);
    let mut program = parsed.program;
    let sem_ret = SemanticBuilder::new().with_build_nodes(true).build(&program);
    assert!(sem_ret.diagnostics.is_empty(), "semantic errors: {:?}", sem_ret.diagnostics);

    let opts =
        PluginOptions { compilation_mode: CompilationMode::Infer, ..PluginOptions::default() };
    let before = allocator.used_bytes();
    let guard = CountGuard::start();
    let res = {
        let semantic = sem_ret.semantic;
        compile(&program, &semantic, &allocator, opts)
    };
    let transformed = match res {
        CompileResult::Success { output: Some(output), .. } => {
            output.transform(&mut program);
            true
        }
        CompileResult::Success { output: None, .. } | CompileResult::Fatal { .. } => false,
    };
    let (large_alloc_ops, peak_live_bytes) = guard.snapshot();
    drop(guard);
    let after = allocator.used_bytes();
    assert!(transformed, "expected multi-component fixture to compile");

    let code = Codegen::new().build(&program).code;
    CompileRun {
        code,
        arena_delta_bytes: after.saturating_sub(before),
        large_alloc_ops,
        peak_live_bytes,
    }
}

#[test]
fn lint_zero_caller_ast_arena_growth() {
    let _lock = SERIAL_LOCK.lock().unwrap_or_else(PoisonError::into_inner);

    let valid_source = gen_multi_component(8);
    let (delta_default, _) = run_lint_measure_arena(&valid_source, lint_options(true));
    assert_eq!(
        delta_default, 0,
        "default lint() wrote {delta_default} bytes into caller AST arena (expected 0)"
    );

    let (delta_full, _) = run_lint_measure_arena(&valid_source, lint_options(false));
    assert_eq!(
        delta_full, 0,
        "full lint() wrote {delta_full} bytes into caller AST arena (expected 0)"
    );

    // Also cover diagnostic/error paths so failed function compilations write 0 caller AST bytes.
    let mut with_error = String::from(
        "import { useState } from 'react';\n\
         export function BadHook(props: { flag: boolean }) {\n\
           if (props.flag) {\n\
             const [x] = useState(0);\n\
             return <div>{x}</div>;\n\
           }\n\
           return null;\n\
         }\n",
    );
    with_error.push_str(&gen_multi_component(4));

    let (delta_err_default, diags_default) =
        run_lint_measure_arena(&with_error, lint_options(true));
    assert!(diags_default > 0, "expected BadHook to emit at least one lint diagnostic");
    assert_eq!(
        delta_err_default, 0,
        "default lint() on file with diagnostics wrote {delta_err_default} bytes into caller AST arena"
    );

    let (delta_err_full, diags_full) = run_lint_measure_arena(&with_error, lint_options(false));
    assert!(diags_full > 0, "expected BadHook to emit at least one lint diagnostic in full mode");
    assert_eq!(
        delta_err_full, 0,
        "full lint() on file with diagnostics wrote {delta_err_full} bytes into caller AST arena"
    );
}

#[test]
fn compile_multi_component_bounded_caller_arena_and_scratch_reuse() {
    let _lock = SERIAL_LOCK.lock().unwrap_or_else(PoisonError::into_inner);

    let source_20 = gen_multi_component(20);
    let source_40 = gen_multi_component(40);

    // Warm up the thread-local CompilerWorkspace once so subsequent runs measure steady-state reuse.
    let first_20 = run_compile_measure(&source_20);
    let second_20 = run_compile_measure(&source_20);
    let run_40 = run_compile_measure(&source_40);

    // Reusing the scratch arena and environment buffers must produce byte-identical output.
    assert_eq!(
        first_20.code, second_20.code,
        "workspace reuse changed compiled output between consecutive compiles"
    );

    // Caller AST arena growth must stay bounded to surviving emitted AST nodes (~12 KiB/component
    // with the scratch arena vs ~54 KiB/component when HIR/ReactiveFunction leak into the caller
    // arena).
    let bytes_per_comp_40 = run_40.arena_delta_bytes / 40;
    assert!(
        bytes_per_comp_40 < 24_000,
        "caller AST arena grew by {bytes_per_comp_40} B/component ({} B total for 40 components); \
         ephemeral IR is likely leaking into the caller AST arena",
        run_40.arena_delta_bytes,
    );

    // Steady-state multi-component compilation must reuse the retained scratch arena across
    // functions rather than allocating fresh large (>= 32 KiB) arena chunks per component.
    assert!(
        second_20.large_alloc_ops <= 2,
        "expected steady-state 20-component compile to reuse scratch chunks (got {} allocations >= {} B)",
        second_20.large_alloc_ops,
        LARGE_ALLOC_THRESHOLD,
    );
    assert!(
        run_40.large_alloc_ops <= 4,
        "expected steady-state 40-component compile to reuse scratch chunks (got {} allocations >= {} B)",
        run_40.large_alloc_ops,
        LARGE_ALLOC_THRESHOLD,
    );

    // Peak live heap during compiling 40 components must remain bounded (no accumulation of
    // per-function scratch arenas or IR buffers across the 40 components).
    assert!(
        run_40.peak_live_bytes < 4 * 1024 * 1024,
        "expected bounded peak live heap during 40-component compile, got {} B",
        run_40.peak_live_bytes,
    );
}
