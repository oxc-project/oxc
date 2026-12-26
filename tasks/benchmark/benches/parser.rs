use std::fmt::Write;

use oxc_allocator::Allocator;
use oxc_ast_visit::utf8_to_utf16::Utf8ToUtf16;
use oxc_benchmark::{BenchmarkId, Criterion, black_box, criterion_group, criterion_main};
use oxc_estree_tokens::{ESTreeTokenOptionsJS, to_estree_tokens_json};
use oxc_parser::{ParseOptions, ParserReturn, Source, config::RuntimeParserConfig};
use oxc_span::SourceType;
use oxc_tasks_common::TestFiles;

fn bench_parser(criterion: &mut Criterion) {
    let mut group = criterion.benchmark_group("parser");

    for file in TestFiles::minimal().files() {
        let id = BenchmarkId::from_parameter(&file.file_name);
        let source_text = &file.source_text;
        let source_type = file.source_type;

        group.bench_function(id, |b| {
            // Do not include initializing allocator in benchmark.
            // User code would likely reuse the same allocator over and over to parse multiple files,
            // so we do the same here.
            let mut allocator = Allocator::default();

            b.iter_with_setup_wrapper(|runner| {
                allocator.reset();

                // Do not include copying source text into arena in benchmark.
                // In real-world usage, user would load source direct from a file.
                let source = Source::from_str(source_text, source_type, &allocator);

                runner.run(|| {
                    source.parse_with_options(ParseOptions {
                        parse_regular_expression: true,
                        ..ParseOptions::default()
                    })
                });
            });
        });
    }

    for count in [256, 4096] {
        let mut text = String::new();
        for i in 0..count {
            writeln!(text, "import {{ x{i} }} from 'p{i}'; export {{ x{i} }};").unwrap();
        }

        group.bench_function(BenchmarkId::new("reexport_imports", count), |b| {
            let mut allocator = Allocator::default();
            b.iter_with_setup_wrapper(|runner| {
                allocator.reset();
                let source = Source::from_str(&text, SourceType::mjs(), &allocator);
                runner.run(|| source.parse());
            });
        });
    }

    group.finish();
}

fn bench_estree(criterion: &mut Criterion) {
    let mut group = criterion.benchmark_group("estree");

    for file in TestFiles::complicated().files().iter().take(1) {
        let id = BenchmarkId::from_parameter(&file.file_name);
        let source_text = &file.source_text;
        let source_type = file.source_type;
        let mut allocator = Allocator::default();

        group.bench_function(id, |b| {
            b.iter_with_setup_wrapper(|runner| {
                allocator.reset();

                let mut program = Source::from_str(source_text, source_type, &allocator)
                    .parse_with_options(ParseOptions {
                        parse_regular_expression: true,
                        enable_ident_hashes: false,
                        ..ParseOptions::default()
                    })
                    .program;

                runner.run(|| {
                    let span_converter = Utf8ToUtf16::new(program.source_text);
                    span_converter.convert_program_and_comments(&mut program);

                    black_box(program.to_estree_json_with_fixes(true, false));
                    program
                });
            });
        });
    }

    group.finish();
}

fn bench_estree_tokens(criterion: &mut Criterion) {
    let mut group = criterion.benchmark_group("estree_tokens");

    for file in TestFiles::complicated().files().iter().take(1) {
        let id = BenchmarkId::from_parameter(&file.file_name);
        let source_text = &file.source_text;
        let source_type = file.source_type;
        let mut allocator = Allocator::default();

        group.bench_function(id, |b| {
            b.iter_with_setup_wrapper(|runner| {
                allocator.reset();

                // Use `RuntimeParserConfig` (runtime config), same as NAPI parser package will.
                // `bench_estree` uses `NoTokensParserConfig` (implicitly as default).
                // Usually it's inadvisable to use 2 different configs in the same application,
                // but this is just a benchmark, and it's better if we don't entwine this benchmark with `bench_estree`.
                let config = RuntimeParserConfig::new(true);

                let ret = Source::from_str(source_text, source_type, &allocator).parse_with_config(
                    ParseOptions {
                        parse_regular_expression: true,
                        enable_ident_hashes: false,
                        ..ParseOptions::default()
                    },
                    config,
                );
                let ParserReturn { program, tokens, .. } = ret;

                // Creating span converter is not performed in measured section, as we only want to measure tokens.
                // Span converter needs to be created anyway for serializing AST.
                let span_converter = Utf8ToUtf16::new(program.source_text);

                runner.run(|| {
                    let tokens_json = to_estree_tokens_json(
                        &tokens,
                        &program,
                        program.source_text,
                        &span_converter,
                        ESTreeTokenOptionsJS,
                    );
                    let tokens_json = black_box(tokens_json);
                    // Allocate tokens JSON into arena, same as linter and NAPI parser package do
                    let _tokens_json = allocator.alloc_str(&tokens_json);

                    program
                });
            });
        });
    }

    group.finish();
}

criterion_group!(parser, bench_parser, bench_estree, bench_estree_tokens);
criterion_main!(parser);
