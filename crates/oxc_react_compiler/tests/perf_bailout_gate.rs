//! Allocation-bound and large-file threshold tests for `oxc_react_compiler`
//! discovery bailout and SIMD non-JSX hook prefiltering.
//!
//! Uses a test-only `#[global_allocator]` with Oxc's bump `Allocator` backed
//! directly by `std::alloc::System` so arena chunk growth never pollutes heap
//! counts. Assertions use deterministic allocation counts rather than wall-clock
//! timers.

use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
    fmt::Write as _,
    sync::{
        Mutex, Once, PoisonError,
        atomic::{AtomicUsize, Ordering},
    },
};

use oxc_allocator::Allocator;
use oxc_parser::Source;
use oxc_react_compiler::{
    CompilationMode, CompileResult, CompilerOutputMode, ExhaustiveEffectDepsMode, PluginOptions,
    compile, lint,
};
use oxc_semantic::SemanticBuilder;
use oxc_span::SourceType;

static SYSTEM: System = System;
static SERIAL_LOCK: Mutex<()> = Mutex::new(());
static WARMUP_ONCE: Once = Once::new();
static ACTIVE_COUNTERS: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    static THREAD_COUNTING: Cell<bool> = const { Cell::new(false) };
    static THREAD_ALLOC_OPS: Cell<usize> = const { Cell::new(0) };
    static THREAD_ALLOC_BYTES: Cell<usize> = const { Cell::new(0) };
}

struct CountingAlloc;

#[global_allocator]
static GLOBAL: CountingAlloc = CountingAlloc;

#[inline]
fn record_thread_alloc(bytes: usize) {
    if ACTIVE_COUNTERS.load(Ordering::Relaxed) != 0 {
        let _ = THREAD_COUNTING.try_with(|active| {
            if active.get() {
                let _ = THREAD_ALLOC_OPS.try_with(|ops| ops.set(ops.get().saturating_add(1)));
                let _ = THREAD_ALLOC_BYTES
                    .try_with(|total| total.set(total.get().saturating_add(bytes)));
            }
        });
    }
}

// SAFETY: Every method delegates directly to `std::alloc::System` with identical
// arguments and preconditions; `const`-initialized TLS updates never allocate or unwind.
unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record_thread_alloc(layout.size());
        // SAFETY: Caller upholds `GlobalAlloc::alloc` layout invariants.
        unsafe { SYSTEM.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: Caller upholds `GlobalAlloc::dealloc` layout invariants.
        unsafe { SYSTEM.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        record_thread_alloc(new_size);
        // SAFETY: Caller upholds `GlobalAlloc::realloc` layout invariants.
        unsafe { SYSTEM.realloc(ptr, layout, new_size) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        record_thread_alloc(layout.size());
        // SAFETY: Caller upholds `GlobalAlloc::alloc_zeroed` layout invariants.
        unsafe { SYSTEM.alloc_zeroed(layout) }
    }
}

struct CountGuard;

impl CountGuard {
    fn start() -> Self {
        THREAD_ALLOC_OPS.with(|ops| ops.set(0));
        THREAD_ALLOC_BYTES.with(|bytes| bytes.set(0));
        ACTIVE_COUNTERS.fetch_add(1, Ordering::SeqCst);
        THREAD_COUNTING.with(|active| active.set(true));
        Self
    }

    fn snapshot(&self) -> (usize, usize) {
        (THREAD_ALLOC_OPS.with(Cell::get), THREAD_ALLOC_BYTES.with(Cell::get))
    }
}

impl Drop for CountGuard {
    fn drop(&mut self) {
        THREAD_COUNTING.with(|active| active.set(false));
        ACTIVE_COUNTERS.fetch_sub(1, Ordering::SeqCst);
    }
}

#[derive(Debug, Clone, Copy)]
struct AllocMetrics {
    heap_ops: usize,
    heap_bytes: usize,
    arena_delta_bytes: usize,
}

fn warm_up_statics() {
    WARMUP_ONCE.call_once(|| {
        let allocator = Allocator::new_in_parent(&SYSTEM);
        let src =
            "export function Warmup(props: any) { const x = { a: props.a }; return <div>{x.a}</div>; }";
        let parsed = Source::from_str(src, SourceType::tsx().with_module(true), &allocator).parse();
        let semantic =
            SemanticBuilder::new().with_build_nodes(true).build(&parsed.program).semantic;
        let _ = compile(&parsed.program, &semantic, &allocator, PluginOptions::default());
        let _ = lint(&parsed.program, &semantic, &allocator, oxlint_options());
    });
}

fn oxlint_options() -> PluginOptions {
    let mut opts = PluginOptions {
        compilation_mode: CompilationMode::Infer,
        output_mode: Some(CompilerOutputMode::Lint),
        lint_skip_reactive_scope_passes: true,
        ..PluginOptions::default()
    };
    opts.environment.validate_hooks_usage = Some(true);
    opts.environment.validate_exhaustive_memoization_dependencies = Some(true);
    opts.environment.validate_exhaustive_effect_dependencies = ExhaustiveEffectDepsMode::All;
    opts.environment.validate_ref_access_during_render = Some(true);
    opts.environment.validate_no_set_state_in_render = Some(true);
    opts.environment.validate_no_set_state_in_effects = Some(true);
    opts.environment.validate_no_jsx_in_try_statements = Some(true);
    opts.environment.validate_no_impure_functions_in_render = Some(true);
    opts.environment.validate_static_components = Some(true);
    opts.environment.validate_no_freezing_known_mutable_functions = true;
    opts.environment.validate_no_void_use_memo = Some(true);
    opts.environment.validate_no_derived_computations_in_effects = Some(true);
    opts
}

fn gen_non_react_utility_file(count: usize) -> String {
    let mut s = String::from("\"use strict\";\n");
    for i in 0..count {
        let _ = writeln!(
            s,
            "export function FormatRecord{i}(input: number, scale: number): number {{
  \"use strict\";
  const base = input * scale + {i};
  return base > 0 ? base : -base;
}}
export function useMetric{i}(a: number, b: number): number {{
  \"use strict\";
  return a + b + {i};
}}"
        );
    }
    s
}

fn measure_lint(source: &str, source_type: SourceType, options: PluginOptions) -> AllocMetrics {
    warm_up_statics();
    let allocator = Allocator::new_in_parent(&SYSTEM);
    let parsed = Source::from_str(source, source_type, &allocator).parse();
    assert!(parsed.diagnostics.is_empty(), "fixture must parse cleanly: {:?}", parsed.diagnostics);
    let semantic = SemanticBuilder::new().with_build_nodes(true).build(&parsed.program).semantic;

    let arena_before = allocator.used_bytes();
    let (result, heap_ops, heap_bytes) = {
        let guard = CountGuard::start();
        let result = lint(&parsed.program, &semantic, &allocator, options);
        let (ops, bytes) = guard.snapshot();
        (result, ops, bytes)
    };
    let arena_delta_bytes = allocator.used_bytes().saturating_sub(arena_before);
    assert!(!result.fatal, "lint unexpectedly fatal: {:?}", result.diagnostics);

    AllocMetrics { heap_ops, heap_bytes, arena_delta_bytes }
}

fn measure_compile_bailout(
    source: &str,
    source_type: SourceType,
    options: PluginOptions,
) -> AllocMetrics {
    warm_up_statics();
    let allocator = Allocator::new_in_parent(&SYSTEM);
    let parsed = Source::from_str(source, source_type, &allocator).parse();
    assert!(parsed.diagnostics.is_empty(), "fixture must parse cleanly: {:?}", parsed.diagnostics);
    let semantic = SemanticBuilder::new().with_build_nodes(true).build(&parsed.program).semantic;

    let arena_before = allocator.used_bytes();
    let (result, heap_ops, heap_bytes) = {
        let guard = CountGuard::start();
        let result = compile(&parsed.program, &semantic, &allocator, options);
        let (ops, bytes) = guard.snapshot();
        (result, ops, bytes)
    };
    let arena_delta_bytes = allocator.used_bytes().saturating_sub(arena_before);
    match result {
        CompileResult::Success { output: None, diagnostics } => {
            assert!(diagnostics.is_empty(), "unexpected diagnostics on bailout: {diagnostics:?}");
        }
        CompileResult::Success { output: Some(_), .. } => {
            panic!("non-React utility file unexpectedly rewrote");
        }
        CompileResult::Fatal { diagnostics } => {
            panic!("non-React utility file unexpectedly fatal: {diagnostics:?}");
        }
    }

    AllocMetrics { heap_ops, heap_bytes, arena_delta_bytes }
}

#[test]
fn perf_non_react_lint_bailout_zero_allocs() {
    let _lock = SERIAL_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let st = SourceType::ts().with_module(true);
    let metrics = measure_lint(&gen_non_react_utility_file(200), st, oxlint_options());
    assert!(
        metrics.heap_ops == 0 && metrics.heap_bytes == 0 && metrics.arena_delta_bytes == 0,
        "non-React lint() bailout allocated {} heap ops ({} bytes) and {} caller-arena bytes (expected 0)",
        metrics.heap_ops,
        metrics.heap_bytes,
        metrics.arena_delta_bytes,
    );
}

#[test]
fn perf_non_react_compile_bailout_zero_allocs() {
    let _lock = SERIAL_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let st = SourceType::ts().with_module(true);
    let opts =
        PluginOptions { compilation_mode: CompilationMode::Infer, ..PluginOptions::default() };
    let metrics = measure_compile_bailout(&gen_non_react_utility_file(200), st, opts);
    assert!(
        metrics.heap_ops == 0 && metrics.heap_bytes == 0 && metrics.arena_delta_bytes == 0,
        "non-React compile() bailout allocated {} heap ops ({} bytes) and {} caller-arena bytes (expected 0)",
        metrics.heap_ops,
        metrics.heap_bytes,
        metrics.arena_delta_bytes,
    );
}

#[test]
fn perf_large_non_jsx_hook_prefilter_above_threshold() {
    let _lock = SERIAL_LOCK.lock().unwrap_or_else(PoisonError::into_inner);

    // Exceed the 16 KiB adaptive SIMD hook prefilter threshold with non-JSX TypeScript helpers.
    let mut padding = String::with_capacity(20 * 1024);
    for i in 0..400 {
        let _ =
            writeln!(padding, "export function Helper{i}(x: number): number {{ return x + {i}; }}");
    }
    assert!(padding.len() > 16 * 1024);

    let variants: &[(&str, &str, &str)] = &[
        (
            "comment_period",
            "// Initialize state.\n  React.useState(0);",
            "// Initialize state.\n  if (cond) { React.useState(0); }",
        ),
        (
            "comment_function",
            "// Call the hook function\n  useState(0);",
            "// Call the hook function\n  if (cond) { useState(0); }",
        ),
        (
            "comment_ns_member",
            "React // ns\n    .useState(0);",
            "if (cond) { React // ns\n    .useState(0); }",
        ),
        (
            "asi_trailing_decimal",
            "const x = 1.\n  React.useState(0);",
            "if (cond) { const x = 1.\n    React.useState(0); }",
        ),
        ("nbsp_before_hook", "\u{00A0}useState(0);", "if (cond) { \u{00A0}useState(0); }"),
    ];

    let st = SourceType::ts().with_module(true);
    for &(name, valid_call, cond_call) in variants {
        let compile_src = format!(
            "{padding}\nexport function useValid(x: number) {{\n  {valid_call}\n  const a = {{ x }};\n  return a;\n}}\n"
        );
        let allocator = Allocator::new_in_parent(&SYSTEM);
        let parsed = Source::from_str(&compile_src, st, &allocator).parse();
        assert!(parsed.diagnostics.is_empty(), "{name}: parse error: {:?}", parsed.diagnostics);
        let semantic =
            SemanticBuilder::new().with_build_nodes(true).build(&parsed.program).semantic;
        let compile_opts =
            PluginOptions { compilation_mode: CompilationMode::Infer, ..PluginOptions::default() };
        let res = compile(&parsed.program, &semantic, &allocator, compile_opts);
        assert!(
            matches!(res, CompileResult::Success { output: Some(_), .. }),
            "{name}: >16 KiB non-JSX hook must compile"
        );

        let lint_src =
            format!("{padding}\nexport function useBad(cond: boolean) {{\n  {cond_call}\n}}\n");
        let allocator2 = Allocator::new_in_parent(&SYSTEM);
        let parsed2 = Source::from_str(&lint_src, st, &allocator2).parse();
        assert!(parsed2.diagnostics.is_empty(), "{name}: parse error: {:?}", parsed2.diagnostics);
        let semantic2 =
            SemanticBuilder::new().with_build_nodes(true).build(&parsed2.program).semantic;
        let lint_res = lint(&parsed2.program, &semantic2, &allocator2, oxlint_options());
        assert!(
            !lint_res.diagnostics.is_empty(),
            "{name}: >16 KiB non-JSX conditional hook must report lint diagnostics"
        );
    }
}
