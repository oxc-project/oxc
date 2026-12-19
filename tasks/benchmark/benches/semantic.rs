use oxc_allocator::Allocator;
use oxc_benchmark::{BenchmarkId, Criterion, black_box, criterion_group, criterion_main};
use oxc_parser::Source;
use oxc_semantic::{SemanticBuilder, Stats};
use oxc_tasks_common::TestFiles;

fn bench_semantic(criterion: &mut Criterion) {
    bench_build::<false>(criterion, "semantic");
    bench_build::<true>(criterion, "semantic_full_rebuild");
}

fn bench_build<const FULL_REBUILD: bool>(criterion: &mut Criterion, name: &str) {
    let mut group = criterion.benchmark_group(name);
    for file in TestFiles::minimal().files() {
        let id = BenchmarkId::from_parameter(&file.file_name);
        let source_text = &file.source_text;
        let source_type = file.source_type;

        // Create `Allocator` outside of `bench_function`, so same allocator is used for
        // both the warmup and measurement phases
        let mut allocator = Allocator::default();

        group.bench_function(id, |b| {
            b.iter_with_setup_wrapper(|runner| {
                // Reset allocator at start of each iteration
                allocator.reset();

                // Create fresh AST for each iteration, as `SemanticBuilder` alters the AST
                let source = Source::from_str(source_text, source_type, &allocator);
                let program = source.parse().program;
                let program = black_box(program);

                // Collect stats outside the measured section to time semantic analysis alone.
                let stats = Stats::count(&program);
                let build = || {
                    let mut builder = SemanticBuilder::new_compiler();
                    if FULL_REBUILD {
                        builder = builder.with_build_nodes(true);
                    }
                    builder.with_stats(stats).build(&program)
                };
                if FULL_REBUILD {
                    drop(build());
                }

                runner.run(|| {
                    // Include the cost of dropping `Semantic`, but exclude dropping diagnostics
                    // because most real-world inputs have no errors.
                    black_box(build()).diagnostics
                });
            });
        });
    }
    group.finish();
}

criterion_group!(semantic, bench_semantic);
criterion_main!(semantic);
