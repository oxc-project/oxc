use std::path::{Path, PathBuf};

use oxc_allocator::Allocator;
use oxc_benchmark::{BenchmarkId, Criterion, criterion_group, criterion_main};
use oxc_codegen::{Codegen, CodegenOptions};
use oxc_mangler::{MangleOptions, Mangler};
use oxc_parser::Source;
use oxc_semantic::SemanticBuilder;
use oxc_tasks_common::TestFiles;
use oxc_transformer::{TransformOptions, Transformer};

fn bench_codegen(criterion: &mut Criterion) {
    for file in TestFiles::minimal().files() {
        let source_text = &file.source_text;
        let source_type = file.source_type;
        let allocator = Allocator::default();

        let parser_ret = Source::from_str(source_text, source_type, &allocator).parse();
        assert!(parser_ret.diagnostics.is_empty());
        let mut program = parser_ret.program;

        let scoping =
            SemanticBuilder::new().with_enum_eval(true).build(&program).semantic.into_scoping();

        let transform_options = TransformOptions::enable_all();
        let transformer_ret =
            Transformer::new(&allocator, Path::new(&file.file_name), &transform_options)
                .build_with_scoping(scoping, &mut program);
        assert!(transformer_ret.diagnostics.is_empty());

        for ascii_only in [false, true] {
            for sourcemap_enabled in [false, true] {
                let name = format!(
                    "codegen{}{}",
                    if ascii_only { "_ascii_only" } else { "" },
                    if sourcemap_enabled { "" } else { "_no_sourcemap" }
                );

                let id = BenchmarkId::from_parameter(&file.file_name);
                let mut group = criterion.benchmark_group(name);
                group.bench_function(id, |b| {
                    b.iter_with_large_drop(|| {
                        Codegen::new()
                            .with_options(CodegenOptions {
                                ascii_only,
                                source_map_path: sourcemap_enabled
                                    .then(|| PathBuf::from(&file.file_name)),
                                ..CodegenOptions::default()
                            })
                            .build(&program)
                    });
                });
                group.finish();
            }
        }

        let mangled = Mangler::new()
            .with_options(MangleOptions { top_level: Some(true), ..MangleOptions::default() })
            .build(&program);
        for (name, sourcemap_enabled) in
            [("codegen_mangled", true), ("codegen_mangled_no_sourcemap", false)]
        {
            let id = BenchmarkId::from_parameter(&file.file_name);
            let mut group = criterion.benchmark_group(name);
            group.bench_function(id, |b| {
                b.iter_with_setup_wrapper(|runner| {
                    // Codegen consumes the mangler's output, so clone it outside the timed region.
                    let scoping = mangled.scoping.clone_in_with_semantic_ids_with_another_arena();
                    let mappings = mangled.class_private_mappings.clone();
                    runner.run(|| {
                        Codegen::new()
                            .with_options(CodegenOptions {
                                source_map_path: sourcemap_enabled
                                    .then(|| PathBuf::from(&file.file_name)),
                                ..CodegenOptions::default()
                            })
                            .with_scoping(Some(scoping))
                            .with_private_member_mappings(Some(mappings))
                            .build(&program)
                    });
                });
            });
            group.finish();
        }
    }
}

criterion_group!(codegen, bench_codegen);
criterion_main!(codegen);
