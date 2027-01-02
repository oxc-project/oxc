//! Deterministic allocation-count regression tests for multi-component lowering
//! and per-file `CompiledEnvironmentTemplate` reuse.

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

fn gen_multi_component(count: usize) -> String {
    let mut s = String::new();
    for i in 0..count {
        for k in 0..120 {
            let _ = writeln!(s, "const k_{i}_{k} = {k};");
        }
        let _ = writeln!(
            s,
            "export function Comp{i}(props: any) {{\n  return <div data-k={{k_{i}_0}}>{{props.v}}</div>;\n}}"
        );
    }
    s
}

#[test]
fn perf_multi_component_linear_lowering_scaling() {
    let _lock = SERIAL_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let st = SourceType::tsx().with_module(true);
    let m_small = measure_compile(&gen_multi_component(10), st, PluginOptions::default());
    let m_large = measure_compile(&gen_multi_component(40), st, PluginOptions::default());
    let ops_r = ratio(m_large.heap_ops, m_small.heap_ops);
    let bytes_r = ratio(m_large.heap_bytes, m_small.heap_bytes);
    assert!(
        ops_r < 6.0 && bytes_r < 6.0,
        "multi-component lowering scaling ratio ops={ops_r:.2}x bytes={bytes_r:.2}x >= 6.0x (M=10: {} ops/{} B, M=40: {} ops/{} B)",
        m_small.heap_ops,
        m_small.heap_bytes,
        m_large.heap_ops,
        m_large.heap_bytes,
    );
}
