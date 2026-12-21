//! Deterministic performance regression tests for linearized aliasing effects,
//! async callable contexts, and aliasing range inference.
//!
//! Each test measures system-heap allocation counts and byte totals via a
//! test-only `#[global_allocator]` with Oxc's bump `Allocator` backed directly
//! by `std::alloc::System` so arena chunk growth never pollutes heap counts.
//! Because zero wall-clock timers are used in assertions, these checks are
//! deterministic across debug/release builds and loaded CI runners.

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
use oxc_react_compiler::{CompileResult, PluginOptions, compile};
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
}

fn warm_up_statics() {
    WARMUP_ONCE.call_once(|| {
        let allocator = Allocator::new_in_parent(&SYSTEM);
        let src = "export function Warmup(props: any) { const x = { a: props.a }; return <div>{x.a}</div>; }";
        let parsed = Source::from_str(src, SourceType::tsx().with_module(true), &allocator).parse();
        let semantic =
            SemanticBuilder::new().with_build_nodes(true).build(&parsed.program).semantic;
        let _ = compile(&parsed.program, &semantic, &allocator, PluginOptions::default());
    });
}

fn measure_compile(source: &str, source_type: SourceType, options: PluginOptions) -> AllocMetrics {
    warm_up_statics();
    let allocator = Allocator::new_in_parent(&SYSTEM);
    let parsed = Source::from_str(source, source_type, &allocator).parse();
    assert!(
        parsed.diagnostics.is_empty(),
        "perf fixture must parse cleanly: {:?}",
        parsed.diagnostics
    );
    let semantic = SemanticBuilder::new().with_build_nodes(true).build(&parsed.program).semantic;

    let (result, heap_ops, heap_bytes) = {
        let guard = CountGuard::start();
        let result = compile(&parsed.program, &semantic, &allocator, options);
        let (ops, bytes) = guard.snapshot();
        (result, ops, bytes)
    };

    match result {
        CompileResult::Success { output: Some(_), diagnostics } => {
            assert!(
                diagnostics.is_empty(),
                "perf fixture compiled with unexpected diagnostics: {diagnostics:?}"
            );
        }
        CompileResult::Success { output: None, diagnostics } => {
            panic!("perf fixture did not rewrite (diagnostics: {diagnostics:?})");
        }
        CompileResult::Fatal { diagnostics } => {
            panic!("perf fixture failed compilation: {diagnostics:?}");
        }
    }

    AllocMetrics { heap_ops, heap_bytes }
}

#[expect(clippy::cast_precision_loss)]
fn ratio(large: usize, small: usize) -> f64 {
    (large as f64) / (small.max(1) as f64)
}

/// Component with `n` pre-loop objects and `n / 2` sequential `for` loops with
/// loop-carried reassignments and capturing callbacks, exercising abstract-state
/// scaling in `infer_mutation_aliasing_effects`.
fn gen_loop_mutations_callbacks(n: usize) -> String {
    let mut s = String::from("export function LoopComponent(props: any) {\n");
    for i in 0..n {
        let _ = writeln!(s, "  const cfg{i} = {{ k: {i}, v: props.base }};");
    }
    s.push_str("  let acc = 0;\n  const out: any[] = [];\n");
    let loops = (n / 2).max(2);
    for l in 0..loops {
        let idx = l % n;
        let _ = writeln!(
            s,
            "  for (let i{l} = 0; i{l} < props.limit; i{l}++) {{\n\
             \x20   if (i{l} % 2 === 0) {{\n\
             \x20     acc += cfg{idx}.k;\n\
             \x20     out.push({{ idx: i{l}, cfg: cfg{idx}, cb: () => cfg{idx}.v + acc }});\n\
             \x20   }} else {{\n\
             \x20     acc += 1;\n\
             \x20   }}\n\
             \x20 }}"
        );
    }
    s.push_str("  return <div>{out.length + acc}</div>;\n}\n");
    s
}

/// Component with `n` sibling `async` closures joined through SSA phi merges
/// alongside a synchronous nested context store (so `async_callable_contexts`
/// runs), exercising `O(N^3)` abstract-state cloning vs persistent `CowRadixTree`.
fn gen_sibling_async_closures(n: usize) -> String {
    let mut s = String::from("export function AsyncSiblings(props: any) {\n");
    s.push_str("  let seed = 0;\n  const init = () => { seed = props.init; };\n  init();\n");
    s.push_str("  let handler = async () => seed;\n");
    for i in 0..n {
        let _ = writeln!(
            s,
            "  const fn{i} = async () => {{\n\
             \x20   const r = await props.fetch({i});\n\
             \x20   return r + seed;\n\
             \x20 }};\n\
             \x20 if (props.c{i}) {{\n\
             \x20   handler = fn{i};\n\
             \x20 }}"
        );
    }
    s.push_str("  return <button onClick={handler}>{seed}</button>;\n}\n");
    s
}

/// Component with `n` ternaries and a nested cleanup closure that stores to a
/// captured variable, so `has_nested_context_store` enables
/// `async_callable_contexts` on a loop-free CFG with O(n) blocks. Retaining one
/// per-block state there used to cost O(n^2) memory (issue #31846).
fn gen_nested_store_ternaries(n: usize) -> String {
    let mut s = String::from("import { useEffect } from \"react\";\n");
    s.push_str("export function Test(props: any) {\n");
    s.push_str(
        "  useEffect(() => {\n    let active = true;\n    return () => {\n      active = false;\n    };\n  }, []);\n\n",
    );
    for i in 0..n {
        let _ = writeln!(s, "  const v{i} = props.a{i} ? props.b{i} : props.c{i};");
    }
    s.push_str("  return <div>{[");
    for i in 0..n {
        if i > 0 {
            s.push_str(", ");
        }
        let _ = write!(s, "v{i}");
    }
    s.push_str("]}</div>;\n}\n");
    s
}

/// Component with `n` chained aliasing objects and transitive mutations,
/// exercising BFS subsumption scaling in `infer_mutation_aliasing_ranges`.
fn gen_single_rich(n: usize) -> String {
    let mut s = String::from("import { useState } from \"react\";\n");
    s.push_str("export function RichComponent(props: any) {\n");
    s.push_str("  const [count, setCount] = useState(props.init ?? 0);\n");
    s.push_str("  const root = { prev: null as any, v: count };\n");
    for i in 0..n {
        let prev = if i == 0 { "root".to_owned() } else { format!("node{}", i - 1) };
        let _ = writeln!(s, "  const node{i} = {{ prev: {prev}, v: props.tag }};");
        let _ = writeln!(s, "  props.mutate(node{i});");
    }
    let _ = writeln!(s, "  const onClick = () => setCount(node{}.v);", n - 1);
    let _ = writeln!(s, "  return <button onClick={{onClick}}>{{node{}.v}}</button>;\n}}", n - 1);
    s
}

#[test]
fn perf_loop_mutations_aliasing_effects_linear_scaling() {
    let _lock = SERIAL_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let st = SourceType::tsx().with_module(true);
    let small = measure_compile(&gen_loop_mutations_callbacks(10), st, PluginOptions::default());
    let large = measure_compile(&gen_loop_mutations_callbacks(40), st, PluginOptions::default());
    let ops_r = ratio(large.heap_ops, small.heap_ops);
    let bytes_r = ratio(large.heap_bytes, small.heap_bytes);
    assert!(
        ops_r < 6.0 && bytes_r < 6.0,
        "loop_mutations scaling regression: ops={ops_r:.2}x ({} -> {} ops), bytes={bytes_r:.2}x ({} -> {} B) (expected < 6.0x)",
        small.heap_ops,
        large.heap_ops,
        small.heap_bytes,
        large.heap_bytes,
    );
}

#[test]
fn perf_sibling_async_closures_linear_scaling() {
    let _lock = SERIAL_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let st = SourceType::tsx().with_module(true);
    let small = measure_compile(&gen_sibling_async_closures(10), st, PluginOptions::default());
    let large = measure_compile(&gen_sibling_async_closures(40), st, PluginOptions::default());
    let ops_r = ratio(large.heap_ops, small.heap_ops);
    let bytes_r = ratio(large.heap_bytes, small.heap_bytes);
    assert!(
        ops_r < 6.0 && bytes_r < 6.0,
        "async_closures scaling regression: ops={ops_r:.2}x ({} -> {} ops), bytes={bytes_r:.2}x ({} -> {} B) (expected < 6.0x)",
        small.heap_ops,
        large.heap_ops,
        small.heap_bytes,
        large.heap_bytes,
    );
}

#[test]
fn perf_context_store_ternaries_linear_scaling() {
    let _lock = SERIAL_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let st = SourceType::tsx().with_module(true);
    let small = measure_compile(&gen_nested_store_ternaries(40), st, PluginOptions::default());
    let large = measure_compile(&gen_nested_store_ternaries(160), st, PluginOptions::default());
    let ops_r = ratio(large.heap_ops, small.heap_ops);
    let bytes_r = ratio(large.heap_bytes, small.heap_bytes);
    assert!(
        ops_r < 6.0 && bytes_r < 6.0,
        "context_store_ternaries scaling regression: ops={ops_r:.2}x ({} -> {} ops), bytes={bytes_r:.2}x ({} -> {} B) (expected < 6.0x)",
        small.heap_ops,
        large.heap_ops,
        small.heap_bytes,
        large.heap_bytes,
    );
}

#[test]
fn perf_aliasing_ranges_chained_mutations_linear_scaling() {
    let _lock = SERIAL_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let st = SourceType::tsx().with_module(true);
    let small = measure_compile(&gen_single_rich(36), st, PluginOptions::default());
    let large = measure_compile(&gen_single_rich(144), st, PluginOptions::default());
    let ops_r = ratio(large.heap_ops, small.heap_ops);
    let bytes_r = ratio(large.heap_bytes, small.heap_bytes);
    assert!(
        ops_r < 6.0 && bytes_r < 6.0,
        "aliasing_ranges chained-mutations scaling regression: ops={ops_r:.2}x ({} -> {} ops), bytes={bytes_r:.2}x ({} -> {} B) (expected < 6.0x)",
        small.heap_ops,
        large.heap_ops,
        small.heap_bytes,
        large.heap_bytes,
    );
}
