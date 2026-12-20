//! Deterministic allocation-count regression tests for `enter_ssa` and `rename_variables`.
//!
//! Guards against `O(2^N)` double recursion in `rename_variables` / `ReactiveFunctionVisitor`
//! on nested closures and `O(B^2)` dominator/predecessor walks in `enter_ssa` on long
//! sequential basic-block chains without relying on wall-clock timers.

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
use oxc_react_compiler::{CompilationMode, CompileResult, PluginOptions, compile};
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
        let src =
            "export function Warmup(props: any) { const x = { a: props.a }; return <div>{x.a}</div>; }";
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

fn gen_deep_closures(depth: usize) -> String {
    let mut s = String::from("export function Component(props: any) {\n");
    for i in 0..depth {
        let _ = writeln!(s, "  const f{i} = () => {{");
    }
    s.push_str("    return props.a;\n");
    for i in (0..depth).rev() {
        if i + 1 < depth {
            let _ = writeln!(s, "    return f{};", i + 1);
        }
        s.push_str("  };\n");
    }
    s.push_str("  return <button onClick={f0}>{props.label}</button>;\n}\n");
    s
}

fn gen_sequential_blocks(count: usize) -> String {
    let mut s = String::from("export function App({ label }: any) {\n  return (\n    <>\n");
    for i in 0..count {
        let _ = writeln!(s, "      <div data-id={{(label, {i})}} />");
    }
    s.push_str("    </>\n  );\n}\n");
    s
}

#[test]
fn perf_rename_variables_linear_in_nested_closures() {
    let _lock = SERIAL_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let st = SourceType::tsx().with_module(true);
    let m_small = measure_compile(&gen_deep_closures(8), st, PluginOptions::default());
    let m_large = measure_compile(&gen_deep_closures(16), st, PluginOptions::default());
    let r = ratio(m_large.heap_ops, m_small.heap_ops);
    assert!(
        r < 12.0,
        "rename_variables nested-closure heap-alloc ratio {r:.2}x >= 12.0x (depth 8: {} ops, depth 16: {} ops)",
        m_small.heap_ops,
        m_large.heap_ops,
    );
}

#[test]
fn perf_enter_ssa_bounded_allocs_on_sequential_blocks() {
    let _lock = SERIAL_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let st = SourceType::tsx().with_module(true);
    let m_small = measure_compile(&gen_sequential_blocks(80), st, PluginOptions::default());
    let m_large = measure_compile(&gen_sequential_blocks(320), st, PluginOptions::default());
    let ops_r = ratio(m_large.heap_ops, m_small.heap_ops);
    assert!(
        ops_r < 6.0 && m_large.heap_ops < 80_000,
        "enter_ssa sequential-blocks heap allocs: B=80 -> {} ops, B=320 -> {} ops (ratio {ops_r:.2}x, expected < 6.0x and < 80_000 ops)",
        m_small.heap_ops,
        m_large.heap_ops,
    );
}

#[test]
#[ignore = "full 1,500-block cfg-many-sequential-blocks.js fixture; run with `-- --ignored`"]
fn perf_enter_ssa_cfg_many_sequential_blocks_fixture() {
    let _lock = SERIAL_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let source = include_str!("../fixtures/cfg-many-sequential-blocks.js");
    let opts = PluginOptions { compilation_mode: CompilationMode::All, ..PluginOptions::default() };
    let metrics = measure_compile(source, SourceType::jsx(), opts);
    assert!(
        metrics.heap_ops < 250_000,
        "cfg-many-sequential-blocks.js heap allocs {} >= 250_000 ({} bytes)",
        metrics.heap_ops,
        metrics.heap_bytes,
    );
}
