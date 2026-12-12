use oxc_allocator::{Allocator, CloneIn, CloneInOptions, CloneInSemanticIds, CloneInSize};
use oxc_codegen::Codegen;
use oxc_parser::Source;
use oxc_span::SourceType;

const CASES: [(&str, &str); 4] = [
    ("a.js", ""),
    ("a.js", "const a = 'b', c = \"\\u0041\"; label: for (const x of y) { break label; }"),
    ("a.js", "let s = `t${a}u\\n`; /re[gex]/gu.test(s); class K { #p = 1; static { this.#p; } }"),
    (
        "a.tsx",
        "import type { T } from './t'; export default function F<U>(p: T & U) { return <div id=\"x\">{p as any}</div>; }",
    ),
];

/// How strings inside the source text are cloned.
#[derive(Clone, Copy, Debug)]
enum Mode {
    /// Each string is copied.
    CopyEach,
    /// The source text is copied into the new arena first, and strings are slices of that copy.
    CopySourceOnce,
}

/// A clone into an allocator created with `with_capacity` of its `CloneInSize` uses at most that
/// size, and prints the same code. Unless it shares the source text uncloned, it doesn't borrow
/// from the allocator the AST was parsed into.
#[test]
fn clone_in_size() {
    for (name, source) in CASES {
        let source_type = SourceType::from_path(name).unwrap();

        let [copy_each, copy_source_once] = [Mode::CopyEach, Mode::CopySourceOnce].map(|mode| {
            let allocator = Allocator::default();
            let program = Source::from_str(source, source_type, &allocator).parse().program;
            let expected = Codegen::new().build(&program).code;
            let from = program.source_text;

            let options = CloneInOptions::new(CloneInSemanticIds::With);
            let size = match mode {
                Mode::CopyEach => program.clone_in_size(&options),
                Mode::CopySourceOnce => {
                    program.clone_in_size(&options.share_source_uncloned(from))
                        + from.clone_in_size(&options)
                }
            };
            let new_allocator = Allocator::with_capacity(size);

            let cloned = match mode {
                Mode::CopyEach => program.clone_in_with_options(&options, &new_allocator),
                Mode::CopySourceOnce => {
                    let options = options.share_source_cloned(from, &new_allocator);
                    let cloned = program.clone_in_with_options(&options, &new_allocator);
                    let copy = options.shared_str(from).unwrap();
                    assert!(std::ptr::eq(cloned.source_text, copy), "{source:?}");
                    cloned
                }
            };
            drop(allocator);

            assert!(
                new_allocator.used_bytes() <= size,
                "{source:?} {mode:?}: used more than the size"
            );
            assert_eq!(Codegen::new().build(&cloned).code, expected, "{source:?} {mode:?}");
            size
        });

        // Strings are slices of the source text the AST was parsed from, which the clone borrows
        let share_uncloned = {
            let allocator = Allocator::default();
            let program = Source::from_str(source, source_type, &allocator).parse().program;
            let expected = Codegen::new().build(&program).code;

            let options = CloneInOptions::new(CloneInSemanticIds::With)
                .share_source_uncloned(program.source_text);
            let size = program.clone_in_size(&options);
            let new_allocator = Allocator::with_capacity(size);
            let cloned = program.clone_in_with_options(&options, &new_allocator);

            assert!(std::ptr::eq(cloned.source_text, program.source_text), "{source:?}");
            assert!(new_allocator.used_bytes() <= size, "{source:?}: used more than the size");
            assert_eq!(Codegen::new().build(&cloned).code, expected, "{source:?}");

            // A clone of the clone, sharing the same text
            assert_eq!(cloned.clone_in_size(&options), size, "{source:?}");
            let allocator2 = Allocator::with_capacity(size);
            let cloned2 = cloned.clone_in_with_options(&options, &allocator2);
            assert_eq!(Codegen::new().build(&cloned2).code, expected, "{source:?}");
            size
        };

        // Copying the source text once costs exactly its size more than sharing it uncloned.
        // Copying each string costs more than that, unless there are no strings.
        assert_eq!(
            copy_source_once,
            share_uncloned + source.len().next_multiple_of(align_of::<usize>())
        );
        if source.is_empty() {
            assert_eq!(copy_each, copy_source_once);
        } else {
            assert!(
                copy_each > copy_source_once,
                "{source:?}: strings inside the source were copied"
            );
        }
    }
}

/// Part of an AST can be cloned with the same options, e.g. the statements of a program.
#[test]
fn clone_in_size_statements() {
    for (name, source) in CASES {
        let allocator = Allocator::default();
        let source_type = SourceType::from_path(name).unwrap();
        let program = Source::from_str(source, source_type, &allocator).parse().program;
        let from = program.source_text;

        let options = CloneInOptions::new(CloneInSemanticIds::Without);
        let size = program.body.clone_in_size(&options.share_source_uncloned(from))
            + from.clone_in_size(&options);
        let new_allocator = Allocator::with_capacity(size);
        let options = options.share_source_cloned(from, &new_allocator);
        let body = program.body.clone_in_with_options(&options, &new_allocator);

        assert_eq!(body.len(), program.body.len(), "{source:?}");
        assert!(new_allocator.used_bytes() <= size, "{source:?}: used more than the size");
    }
}
