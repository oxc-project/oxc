use oxc_allocator::{Allocator, CloneIn, CloneInOptions, CloneInSemanticIds, CloneInSize};
use oxc_codegen::Codegen;
use oxc_parser::Parser;
use oxc_span::SourceType;

/// A clone into an allocator created with `with_exact_capacity` of its `CloneInSize` fits without
/// growing, doesn't borrow from the allocator the AST was parsed into, and prints the same code.
/// With `copy_source`, strings inside the source text are slices of one copy of it.
#[test]
fn clone_in_exact_size() {
    let cases = [
        ("a.js", ""),
        ("a.js", "const a = 'b', c = \"\\u0041\"; label: for (const x of y) { break label; }"),
        (
            "a.js",
            "let s = `t${a}u\\n`; /re[gex]/gu.test(s); class K { #p = 1; static { this.#p; } }",
        ),
        (
            "a.tsx",
            "import type { T } from './t'; export default function F<U>(p: T & U) { return <div id=\"x\">{p as any}</div>; }",
        ),
    ];
    for (name, source) in cases {
        let source_type = SourceType::from_path(name).unwrap();

        let [size_without_copy_source, size_with_copy_source] = [false, true].map(|copy_source| {
            let allocator = Allocator::default();
            let program = Parser::new(&allocator, source, source_type).parse().program;
            let expected = Codegen::new().build(&program).code;

            let options = CloneInOptions::new(CloneInSemanticIds::With);
            let options =
                if copy_source { options.copy_source(program.source_text) } else { options };
            let size = program.clone_in_size(&options);
            let new_allocator = Allocator::with_exact_capacity(size);
            let capacity = new_allocator.capacity();

            let cloned = program.clone_in_with_options(&options, &new_allocator);
            drop(allocator);

            assert_eq!(new_allocator.capacity(), capacity, "{source:?}: the allocator grew");
            assert!(new_allocator.used_bytes() <= size, "{source:?}: used more than the size");
            assert_eq!(Codegen::new().build(&cloned).code, expected, "{source:?}");
            size
        });

        // Without `copy_source`, `Program::source_text` is copied, and so is every string inside it.
        // With it, only the source text is copied.
        if source.is_empty() {
            assert_eq!(size_with_copy_source, size_without_copy_source);
        } else {
            assert!(
                size_with_copy_source < size_without_copy_source,
                "{source:?}: strings inside the source text were copied"
            );
        }
    }
}
