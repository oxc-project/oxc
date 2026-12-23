# Indexed AST migration inventory

This branch is a draft. The earlier define-only experiment has been removed.
The target is the existing JS, JSX and TypeScript grammar and all its consumers.
The initial representation is segmented so mutable references can survive arena
growth. A page has a fixed stride. A typed offset selects a row inside that page.
Keeping page context on handles permits multiple programs, mixed source and
synthesized nodes, detached nodes and cross-arena clones without global state.
Offsets are storage locations. Semantic NodeId remains independent.

| Area                    | Work to verify                                                        |
| ----------------------- | --------------------------------------------------------------------- |
| Allocator               | Dense pages, unique row ownership, reset, fixed-size reuse, Miri      |
| Schema and macros       | Indexed field types, inherited variants, 32/64-bit layout assertions  |
| Parser                  | Full grammar, speculative parsing, reparsing, comments, TS and JSX    |
| Builders                | Generated constructors, cloning into a fresh arena, take and replace  |
| Lists and text          | Shared list backing, compact borrowed text, mutable resizing          |
| Spans                   | Separate ranges where mutating consumers permit it, UTF-16 conversion |
| Visitors                | Read and write traversal, ancestry and stable identity                |
| Semantic and linter     | Parent links, symbols, references, node IDs and address locks         |
| Transforms and minifier | Rewrites, insertion, removal, movement and DCE                        |
| Formatter and printer   | Source fidelity, comments and source maps                             |
| Bindings                | ESTree, eager and lazy raw transfer, NAPI, WASM                       |
| Validation              | Workspace tests, generation, Clippy, CI and comparative measurements  |

A 32-bit offset alone cannot resolve a row outside its store. The first step
keeps a page reference per handle. This costs more than a context-free index
and is not a prediction of a speedup. The intended follow-up is to amortize
context across lists and borrowed views. A changing Rust layout must always be
reflected in the raw transfer generators and their tests.
