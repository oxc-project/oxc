//! Deterministic regression tests for `oxc_react_compiler` codegen allocation
//! bounds and span-pruned `CompileOutput::transform`.
//!
//! Uses a test-only `#[global_allocator]` backed by `std::alloc::System` with
//! `Allocator::new_in_parent(&SYSTEM)` so Oxc arena growth is measured via
//! `Allocator::used_bytes()` without polluting system heap allocation counts.
//! Zero wall-clock timers are used anywhere in this file.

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
use oxc_ast::ast::{ClassElement, Declaration, Expression, Statement};
use oxc_codegen::Codegen;
use oxc_parser::Source;
use oxc_react_compiler::{CompileResult, GatingConfig, PluginOptions, compile};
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
        // SAFETY: Caller upholds `GlobalAlloc::dealloc` invariants.
        unsafe { SYSTEM.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        record_thread_alloc(new_size);
        // SAFETY: Caller upholds `GlobalAlloc::realloc` invariants.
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
struct CompileMetrics {
    heap_ops: usize,
    heap_bytes: usize,
    arena_delta_bytes: usize,
}

fn warm_up_statics() {
    WARMUP_ONCE.call_once(|| {
        let allocator = Allocator::new_in_parent(&SYSTEM);
        let src = "export function Warmup(props: any) { return <div>{props.a}</div>; }";
        let parsed = Source::from_str(src, SourceType::tsx().with_module(true), &allocator).parse();
        let semantic =
            SemanticBuilder::new().with_build_nodes(true).build(&parsed.program).semantic;
        let _ = compile(&parsed.program, &semantic, &allocator, PluginOptions::default());
    });
}

fn measure_compile_and_transform(
    source: &str,
    source_type: SourceType,
    options: PluginOptions,
) -> (CompileMetrics, String) {
    warm_up_statics();
    let allocator = Allocator::new_in_parent(&SYSTEM);
    let parsed = Source::from_str(source, source_type, &allocator).parse();
    assert!(parsed.diagnostics.is_empty(), "fixture must parse cleanly: {:?}", parsed.diagnostics);
    let mut program = parsed.program;
    let semantic = SemanticBuilder::new().with_build_nodes(true).build(&program).semantic;

    let arena_before = allocator.used_bytes();
    let (heap_ops, heap_bytes) = {
        let guard = CountGuard::start();
        let result = compile(&program, &semantic, &allocator, options);
        let output = match result {
            CompileResult::Success { output: Some(output), diagnostics } => {
                assert!(diagnostics.is_empty(), "unexpected diagnostics: {diagnostics:?}");
                output
            }
            CompileResult::Success { output: None, diagnostics } => {
                panic!("fixture did not rewrite (diagnostics: {diagnostics:?})");
            }
            CompileResult::Fatal { diagnostics } => {
                panic!("fixture failed compilation: {diagnostics:?}");
            }
        };
        drop(semantic);
        output.transform(&mut program);
        guard.snapshot()
    };
    let arena_delta_bytes = allocator.used_bytes().saturating_sub(arena_before);
    let code = Codegen::new().build(&program).code;

    // Verify the rewritten output parses cleanly.
    let reparse_alloc = Allocator::new_in_parent(&SYSTEM);
    let reparsed = Source::from_str(&code, source_type, &reparse_alloc).parse();
    assert!(
        reparsed.diagnostics.is_empty(),
        "compiled output failed to parse: {:?}",
        reparsed.diagnostics
    );

    (CompileMetrics { heap_ops, heap_bytes, arena_delta_bytes }, code)
}

#[expect(clippy::cast_precision_loss)]
fn ratio(large: usize, small: usize) -> f64 {
    (large as f64) / (small.max(1) as f64)
}

/// Deeply nested JSX tree of `depth` elements: each level's child is a single-use
/// unnamed temporary in codegen, triggering `O(depth^2)` `clone_in_with_semantic_ids`
/// arena cloning if temporaries are cloned instead of moved.
fn gen_nested_jsx(depth: usize) -> String {
    let mut s =
        String::from("export function DeepNestedJsx(props: { label: string }) {\n  return ");
    for i in 0..depth {
        let _ = write!(s, "<div data-d=\"{i}\">");
    }
    s.push_str("<span data-leaf=\"1\">{props.label}</span>");
    for _ in 0..depth {
        s.push_str("</div>");
    }
    s.push_str(";\n}\n");
    s
}

/// Component with `count` independent JSX element bindings combined into a single
/// root element. Each binding is memoized in its own reactive scope while `cx.temp`
/// accumulates entries, exercising `temp_trail` undo-log rollback and zero-alloc
/// dependency/declaration sorting in `ox_codegen_reactive_scope`.
fn gen_multi_scope_jsx(count: usize) -> String {
    let mut s = String::with_capacity(count * 140 + 128);
    s.push_str("export function DeepJsx(props: { items: number[]; label: string }) {\n");
    s.push_str("  let acc = props.label;\n");
    for i in 0..count {
        let _ = writeln!(
            s,
            "  const n{i} = <section data-i=\"{i}\"><span>{{props.items[{i}]}}</span><b>{{acc}}</b></section>;"
        );
    }
    s.push_str("  return <div>");
    for i in 0..count {
        let _ = write!(s, "{{n{i}}}");
    }
    s.push_str("</div>;\n}\n");
    s
}

/// Mixed TypeScript module containing unrelated functions, a variable-declarator
/// arrow, and a class method before a wrapper function declaring nested React
/// components with outlineable callbacks.
fn gen_mixed_module_with_decoys(plain_count: usize) -> String {
    let mut s = String::with_capacity(plain_count * 400 + 1024);
    s.push_str(
        "export function decoyPlainFn(x: number): number { return x + 101; }\n\
         export const decoyArrow = (x: number): number => x + 202;\n\
         export class DecoyClass { decoyMethod(x: number): number { return x + 303; } }\n",
    );
    for i in 0..plain_count {
        let _ = writeln!(
            s,
            "export function computeRecord{i}(input: {{ a: number; b: number }}, scale: number): number {{\n\
             \x20 const base = input.a * scale + input.b + {i};\n\
             \x20 return base > 0 ? base : -base;\n\
             }}"
        );
    }
    s.push_str(
        "export function registerTailComponents() {\n\
         \x20 function TailComponent(props: { count: number; items: number[] }) {\n\
         \x20   const mapped = props.items.map((x) => x + 1);\n\
         \x20   return <section data-c={props.count}>{mapped}</section>;\n\
         \x20 }\n\
         \x20 const TailArrow = (props: { label: string }) => <article>{props.label}</article>;\n\
         \x20 return [TailComponent, TailArrow];\n\
         }\n",
    );
    s
}

#[test]
fn perf_codegen_deep_jsx_bounded_allocations() {
    let _lock = SERIAL_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let st = SourceType::tsx().with_module(true);

    let (small, code_small) =
        measure_compile_and_transform(&gen_nested_jsx(30), st, PluginOptions::default());
    let (large, code_large) =
        measure_compile_and_transform(&gen_nested_jsx(120), st, PluginOptions::default());

    assert!(code_small.contains("_c("), "expected memoized small JSX:\n{code_small}");
    assert!(code_large.contains("_c("), "expected memoized large JSX:\n{code_large}");

    // 4x deeper nesting must scale linearly (~3.4x), not quadratically (~9.6x).
    let arena_ratio = ratio(large.arena_delta_bytes, small.arena_delta_bytes);
    let heap_bytes_ratio = ratio(large.heap_bytes, small.heap_bytes);
    assert!(
        arena_ratio < 5.5 && heap_bytes_ratio < 5.5,
        "deep JSX codegen scaled super-linearly for 4x depth (30 -> 120): \
         arena_ratio={arena_ratio:.2}x ({} -> {} B), heap_bytes_ratio={heap_bytes_ratio:.2}x ({} -> {} B), \
         heap_ops={} -> {}",
        small.arena_delta_bytes,
        large.arena_delta_bytes,
        small.heap_bytes,
        large.heap_bytes,
        small.heap_ops,
        large.heap_ops,
    );
}

#[test]
fn perf_codegen_multi_scope_jsx_bounded_heap_and_arena() {
    let _lock = SERIAL_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let st = SourceType::tsx().with_module(true);

    let (small, _) =
        measure_compile_and_transform(&gen_multi_scope_jsx(40), st, PluginOptions::default());
    let (large, code_large) =
        measure_compile_and_transform(&gen_multi_scope_jsx(160), st, PluginOptions::default());

    assert!(code_large.contains("_c("), "expected memoized multi-scope JSX");

    let heap_ops_ratio = ratio(large.heap_ops, small.heap_ops);
    let heap_bytes_ratio = ratio(large.heap_bytes, small.heap_bytes);
    let arena_ratio = ratio(large.arena_delta_bytes, small.arena_delta_bytes);
    assert!(
        heap_ops_ratio < 4.5 && heap_bytes_ratio < 4.75 && arena_ratio < 5.0,
        "multi-scope JSX codegen scaled super-linearly for 4x size (40 -> 160): \
         heap_ops_ratio={heap_ops_ratio:.2}x ({} -> {}), \
         heap_bytes_ratio={heap_bytes_ratio:.2}x ({} -> {} B), \
         arena_ratio={arena_ratio:.2}x ({} -> {} B)",
        small.heap_ops,
        large.heap_ops,
        small.heap_bytes,
        large.heap_bytes,
        small.arena_delta_bytes,
        large.arena_delta_bytes,
    );
}

#[test]
fn perf_transform_span_pruned_skips_unrelated_functions() {
    let _lock = SERIAL_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    warm_up_statics();
    let st = SourceType::tsx().with_module(true);
    let source = gen_mixed_module_with_decoys(200);

    let allocator = Allocator::new_in_parent(&SYSTEM);
    let parsed = Source::from_str(&source, st, &allocator).parse();
    assert!(parsed.diagnostics.is_empty());
    let mut program = parsed.program;
    let semantic = SemanticBuilder::new().with_build_nodes(true).build(&program).semantic;
    let result = compile(&program, &semantic, &allocator, PluginOptions::default());
    let CompileResult::Success { output: Some(output), diagnostics } = result else {
        panic!("mixed module failed to compile");
    };
    assert!(diagnostics.is_empty());
    drop(semantic);

    // Extract the compiled tail components' semantic `ScopeId`s after `compile()`.
    let tail_fn_body = match program.body.last() {
        Some(Statement::ExportDeclaration(e)) => match &e.declaration {
            Declaration::FunctionDeclaration(f) => f.body.as_ref().expect("wrapper body"),
            _ => panic!("expected wrapper FunctionDeclaration"),
        },
        _ => panic!("expected exported wrapper at end of module"),
    };
    let tail_fn_scope = match &tail_fn_body.statements[0] {
        Statement::FunctionDeclaration(f) => f.scope_id.get().expect("TailComponent scope_id"),
        _ => panic!("expected TailComponent FunctionDeclaration"),
    };
    let tail_arrow_scope = match &tail_fn_body.statements[1] {
        Statement::VariableDeclaration(vd) => match vd.declarations[0].init.as_ref() {
            Some(Expression::ArrowFunctionExpression(arrow)) => {
                arrow.scope_id.get().expect("TailArrow scope_id")
            }
            _ => panic!("expected TailArrow ArrowFunctionExpression"),
        },
        _ => panic!("expected TailArrow VariableDeclaration"),
    };

    // Plant those `ScopeId`s onto unrelated top-level declarations whose spans do not
    // overlap `registerTailComponents`. A span-pruned `VisitMut` skips every earlier
    // statement/declarator/class without ever visiting their bodies; an unpruned walk
    // descends into them, clobbers the decoys, and leaves the tail components uncompiled.
    match &program.body[0] {
        Statement::ExportDeclaration(e) => match &e.declaration {
            Declaration::FunctionDeclaration(f) => f.scope_id.set(Some(tail_fn_scope)),
            _ => panic!("expected decoyPlainFn"),
        },
        _ => panic!("expected decoyPlainFn export"),
    }
    match &program.body[1] {
        Statement::ExportDeclaration(e) => match &e.declaration {
            Declaration::VariableDeclaration(vd) => match vd.declarations[0].init.as_ref() {
                Some(Expression::ArrowFunctionExpression(arrow)) => {
                    arrow.scope_id.set(Some(tail_arrow_scope));
                }
                _ => panic!("expected decoyArrow init"),
            },
            _ => panic!("expected decoyArrow decl"),
        },
        _ => panic!("expected decoyArrow export"),
    }
    match &program.body[2] {
        Statement::ExportDeclaration(e) => match &e.declaration {
            Declaration::ClassDeclaration(cls) => match &cls.body.body[0] {
                ClassElement::MethodDefinition(m) => m.value.scope_id.set(Some(tail_fn_scope)),
                _ => panic!("expected decoyMethod"),
            },
            _ => panic!("expected DecoyClass decl"),
        },
        _ => panic!("expected DecoyClass export"),
    }

    let (xform_ops, xform_bytes) = {
        let guard = CountGuard::start();
        output.transform(&mut program);
        guard.snapshot()
    };

    let code = Codegen::new().build(&program).code;

    // Decoys outside the compiled span must remain completely untouched.
    assert!(
        code.contains("return x + 101;"),
        "span-pruned transform unexpectedly visited and mutated decoyPlainFn:\n{code}"
    );
    assert!(
        code.contains("x + 202"),
        "span-pruned transform unexpectedly visited and mutated decoyArrow:\n{code}"
    );
    assert!(
        code.contains("return x + 303;"),
        "span-pruned transform unexpectedly visited and mutated DecoyClass::decoyMethod:\n{code}"
    );

    // Both tail components must be rewritten and the outlined sibling inserted after TailComponent.
    let tail_section = code
        .split("export function registerTailComponents")
        .nth(1)
        .expect("registerTailComponents preserved");
    assert!(
        tail_section.contains("const $ = _c("),
        "expected TailComponent and TailArrow to be memoized inside registerTailComponents:\n{tail_section}"
    );
    assert!(
        tail_section.contains("function _temp"),
        "expected outlined sibling helper inside registerTailComponents:\n{tail_section}"
    );

    // Transform heap allocations stay O(compiled_targets), independent of the 200 plain helpers.
    assert!(
        xform_ops < 40 && xform_bytes < 8_192,
        "transform allocated unexpectedly on 200 unrelated functions: {xform_ops} ops, {xform_bytes} B"
    );

    let reparse_alloc = Allocator::new_in_parent(&SYSTEM);
    let reparsed = Source::from_str(&code, st, &reparse_alloc).parse();
    assert!(
        reparsed.diagnostics.is_empty(),
        "rewritten output failed to parse: {:?}",
        reparsed.diagnostics
    );
}

#[test]
fn perf_transform_gated_single_clone_and_filtered_imports() {
    let _lock = SERIAL_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    warm_up_statics();
    let st = SourceType::tsx().with_module(true);

    let mut source = String::new();
    for i in 0..160 {
        let _ = writeln!(source, "import {{ helper_{i} }} from \"./mod_{i}\";");
    }
    source.push_str("export function GatedCard(props: { items: number[] }) {\n");
    for i in 0..40 {
        let _ = writeln!(source, "  const v{i} = helper_{i}(props.items[{i}]);");
    }
    source.push_str("  return <div>");
    for i in 0..40 {
        let _ = write!(source, "{{v{i}}}");
    }
    source.push_str("</div>;\n}\n");

    let opts = PluginOptions {
        gating: Some(GatingConfig {
            source: "feature-flags".to_owned(),
            import_specifier_name: "isCompilerEnabled".to_owned(),
        }),
        ..PluginOptions::default()
    };

    let allocator = Allocator::new_in_parent(&SYSTEM);
    let parsed = Source::from_str(&source, st, &allocator).parse();
    assert!(parsed.diagnostics.is_empty());
    let mut program = parsed.program;
    let semantic = SemanticBuilder::new().with_build_nodes(true).build(&program).semantic;
    let result = compile(&program, &semantic, &allocator, opts);
    let CompileResult::Success { output: Some(output), diagnostics } = result else {
        panic!("gated component failed to compile");
    };
    assert!(diagnostics.is_empty());
    drop(semantic);

    let arena_before_xform = allocator.used_bytes();
    let (xform_ops, xform_bytes) = {
        let guard = CountGuard::start();
        output.transform(&mut program);
        guard.snapshot()
    };
    let xform_arena_delta = allocator.used_bytes().saturating_sub(arena_before_xform);

    let code = Codegen::new().build(&program).code;
    assert!(code.contains("isCompilerEnabled()"), "expected gating check in output:\n{code}");
    assert!(code.contains("_c("), "expected memoized branch in gated output:\n{code}");

    // `ox_add_imports_to_program` must ignore the 160 unrelated imports instead of
    // growing `existing_import_indices` to 160 entries (> 12 KB of hash table churn).
    assert!(
        xform_ops < 40 && xform_bytes < 8_192,
        "gated transform allocated too much system heap on 160 unrelated imports: \
         {xform_ops} ops, {xform_bytes} B (arena delta: {xform_arena_delta} B)"
    );
}
