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
    /// Strings are slices of text the caller keeps, with the same contents as the source text.
    ShareCallerText,
}

/// A clone into an allocator created with `with_exact_capacity` of its `CloneInSize` fits without
/// growing, doesn't borrow from the allocator the AST was parsed into, and prints the same code.
#[test]
fn clone_in_exact_size() {
    for (name, source) in CASES {
        let source_type = SourceType::from_path(name).unwrap();
        // The caller's own text, which the parser copied into its arena
        let caller_text = source.to_string();

        let sizes = [Mode::CopyEach, Mode::CopySourceOnce, Mode::ShareCallerText].map(|mode| {
            let allocator = Allocator::default();
            let program = Source::from_str(&caller_text, source_type, &allocator).parse().program;
            let expected = Codegen::new().build(&program).code;
            let from = program.source_text;

            let options = CloneInOptions::new(CloneInSemanticIds::With);
            let size = match mode {
                Mode::CopyEach => program.clone_in_size(&options),
                Mode::CopySourceOnce => {
                    program.clone_in_size(&options.share_source(from, from))
                        + from.clone_in_size(&options)
                }
                Mode::ShareCallerText => {
                    program.clone_in_size(&options.share_source(from, &caller_text))
                }
            };
            let new_allocator = Allocator::with_exact_capacity(size);
            let capacity = new_allocator.capacity();

            let cloned = match mode {
                Mode::CopyEach => program.clone_in_with_options(&options, &new_allocator),
                Mode::CopySourceOnce => {
                    let copy = new_allocator.alloc_str(from);
                    let cloned = program
                        .clone_in_with_options(&options.share_source(from, copy), &new_allocator);
                    assert!(std::ptr::eq(cloned.source_text, copy), "{source:?}");
                    cloned
                }
                Mode::ShareCallerText => {
                    let options = options.share_source(from, &caller_text);
                    let cloned = program.clone_in_with_options(&options, &new_allocator);
                    assert!(std::ptr::eq(cloned.source_text, caller_text.as_str()), "{source:?}");
                    cloned
                }
            };
            drop(allocator);

            assert_eq!(
                new_allocator.capacity(),
                capacity,
                "{source:?} {mode:?}: the allocator grew"
            );
            assert!(
                new_allocator.used_bytes() <= size,
                "{source:?} {mode:?}: used more than the size"
            );
            assert_eq!(Codegen::new().build(&cloned).code, expected, "{source:?} {mode:?}");

            if matches!(mode, Mode::ShareCallerText) {
                // A clone of the clone, sharing the same text
                let options = options.share_source(&caller_text, &caller_text);
                assert_eq!(cloned.clone_in_size(&options), size, "{source:?}");
                let allocator2 = Allocator::with_exact_capacity(size);
                let cloned2 = cloned.clone_in_with_options(&options, &allocator2);
                assert_eq!(Codegen::new().build(&cloned2).code, expected, "{source:?}");
            }
            size
        });

        // Copying the source text once costs exactly its size more than sharing the caller's text.
        // Copying each string costs more than that, unless there are no strings.
        let [copy_each, copy_source_once, share_caller_text] = sizes;
        assert_eq!(copy_source_once, share_caller_text + source.len().next_multiple_of(8));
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
fn clone_in_exact_size_statements() {
    for (name, source) in CASES {
        let allocator = Allocator::default();
        let source_type = SourceType::from_path(name).unwrap();
        let program = Source::from_str(source, source_type, &allocator).parse().program;
        let from = program.source_text;

        let options = CloneInOptions::new(CloneInSemanticIds::Without);
        let size = program.body.clone_in_size(&options.share_source(from, from))
            + from.clone_in_size(&options);
        let new_allocator = Allocator::with_exact_capacity(size);
        let capacity = new_allocator.capacity();
        let copy = new_allocator.alloc_str(from);
        let body =
            program.body.clone_in_with_options(&options.share_source(from, copy), &new_allocator);

        assert_eq!(body.len(), program.body.len(), "{source:?}");
        assert_eq!(new_allocator.capacity(), capacity, "{source:?}: the allocator grew");
        assert!(new_allocator.used_bytes() <= size, "{source:?}: used more than the size");
    }
}
