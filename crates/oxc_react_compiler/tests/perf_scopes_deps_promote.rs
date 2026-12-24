//! Deterministic allocation-count regression tests for reactive scope sync,
//! dependency propagation, temporary promotion, and non-escaping scope pruning.
//!
//! Guards against superlinear allocation growth in `infer_reactive_scope_variables`,
//! `merge_overlapping_reactive_scopes_hir`, `propagate_scope_dependencies_hir`,
//! `promote_used_temporaries`, and `prune_non_escaping_scopes`, as well as
//! non-convergent fixpoint iterations on long mid-chain optional member expressions,
//! without relying on wall-clock timers.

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

/// Rich single component with `useState`, `n` independent memoized scope clusters
/// (each with an escaping object, JSX element, and property dependencies), and a
/// capturing callback exercising scope sync, dependency propagation, temporary
/// promotion, and non-escaping scope pruning.
fn gen_single_rich_scopes(n: usize) -> String {
    let mut s = String::from("import { useState } from \"react\";\n");
    s.push_str("export function RichScopesComponent(props: any) {\n");
    let _ = writeln!(s, "  const [count, setCount] = useState(props.init ?? 0);");
    for i in 0..n {
        let _ =
            writeln!(s, "  const cfg{i} = {{ id: {i}, label: props.items[{i}].title, count }};");
        let _ = writeln!(
            s,
            "  const el{i} = <section data-i=\"{i}\"><span>{{cfg{i}.label}}</span><b>{{cfg{i}.count}}</b></section>;"
        );
    }
    let _ = writeln!(s, "  const onClick = () => setCount(count + 1);");
    s.push_str("  return <div onClick={onClick}>");
    for i in 0..n {
        let _ = write!(s, "{{el{i}}}");
    }
    s.push_str("</div>;\n}\n");
    s
}

/// Chained `SingleRich` component with `useState`, `n` chained aliasing objects,
/// transitive mutations, and a capturing callback.
fn gen_single_rich_chained(n: usize) -> String {
    let mut s = String::from("import { useState } from \"react\";\n");
    s.push_str("export function RichComponent(props: any) {\n");
    let _ = writeln!(s, "  const [count, setCount] = useState(props.init ?? 0);");
    let _ = writeln!(s, "  const root = {{ prev: null as any, v: count }};");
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
fn perf_single_rich_linear_scope_and_dep_scaling() {
    let _lock = SERIAL_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let st = SourceType::tsx().with_module(true);

    // 4x growth in independent reactive scopes must scale linearly in heap allocations
    // (on upstream/main prior to #31659 this exceeded 5.2x ratio and 175k ops at n=120).
    // Cutting linear per-instruction allocations lowers both counts and can slightly raise
    // the ratio while another pass's superlinear term remains, so also allow total n=120
    // allocations well below the 110k budget.
    let scopes_s = measure_compile(&gen_single_rich_scopes(30), st, PluginOptions::default());
    let scopes_l = measure_compile(&gen_single_rich_scopes(120), st, PluginOptions::default());
    let scopes_ops_r = ratio(scopes_l.heap_ops, scopes_s.heap_ops);
    assert!(
        (scopes_ops_r < 4.8 || scopes_l.heap_ops < 65_000) && scopes_l.heap_ops < 110_000,
        "SingleRich multi-scope scaling: ops={scopes_ops_r:.2}x ({} -> {} ops, expected < 4.8x or < 65,000, and < 110,000)",
        scopes_s.heap_ops,
        scopes_l.heap_ops,
    );

    // Chained SingleRich allocation budget (n = 36 and n = 144).
    let chained_s = measure_compile(&gen_single_rich_chained(36), st, PluginOptions::default());
    let chained_l = measure_compile(&gen_single_rich_chained(144), st, PluginOptions::default());
    let chained_bytes_r = ratio(chained_l.heap_bytes, chained_s.heap_bytes);
    assert!(
        chained_s.heap_ops < 20_000
            && chained_l.heap_ops < 155_000
            && (chained_bytes_r < 6.0 || chained_l.heap_bytes < 16_500_000),
        "SingleRich chained bounds: n=36 -> {} ops / {} B, n=144 -> {} ops / {} B (bytes ratio {chained_bytes_r:.2}x)",
        chained_s.heap_ops,
        chained_s.heap_bytes,
        chained_l.heap_ops,
        chained_l.heap_bytes,
    );
}

/// A 160-link member chain with a mid-chain `?.` at link 80 must converge in a
/// single fixpoint pass in `propagate_scope_dependencies_hir` rather than looping
/// all 100 iterations when `reduce_maybe_optional_chains` undoes `union_with`.
#[test]
fn perf_optional_member_chain_fixpoint_converges_fast() {
    let _lock = SERIAL_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    // Run on a 16 MiB stack thread (matching `tests/snapshot.rs`) because debug-mode
    // recursive member-chain lowering exceeds libtest's default 2 MiB stack.
    let metrics = std::thread::Builder::new()
        .stack_size(16 * 1024 * 1024)
        .spawn(|| {
            let mut chain = String::from("props");
            for i in 0..160 {
                chain.push_str(if i == 80 { "?.a" } else { ".a" });
            }
            let src = format!(
                "function Component(props: any) {{\n  return <div>{{{chain}}}</div>;\n}}\n"
            );
            let st = SourceType::tsx().with_module(true);
            measure_compile(&src, st, PluginOptions::default())
        })
        .unwrap()
        .join()
        .unwrap();
    // Without the net-state fixpoint check this exceeds 1,500,000 heap ops; with the fix it is < 80,000.
    assert!(
        metrics.heap_ops < 200_000,
        "160-link mid-chain optional member fixpoint allocated {} heap ops (expected < 200,000)",
        metrics.heap_ops,
    );
}
