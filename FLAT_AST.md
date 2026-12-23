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

## Current storage contract

The JS, TS, JSX and regular expression schemas use `ArenaRow<'a, T>` for
formerly boxed children. `RowDef` drives generated builders, layout checks,
visitors, traversal and raw transfer. The full parser constructs these edges
during parsing. There is no conversion pass. General-purpose `Box` retains
its original layout for non-AST clients.

- A handle is 12 bytes on 64-bit and 8 bytes on 32-bit. Its non-null base
  and typed 32-bit byte offset identify an initialized slot. The offset
  by itself cannot identify a node. The row owns the slot exclusively.
  A dereference borrows just that slot. Moves preserve the resolved address.
  Cloning creates independent slots in the destination allocator.
- Pages group equal strides, including different node types with the same
  stride. Strides divisible by eight up to 256 bytes with alignment at most
  eight use 2 to 64 slots per page. Other layouts get standalone storage.
  Allocator reset and fixed-block rewind invalidate append cursors.
- Small arena vector buffers of 16 to 512 bytes and alignment at most eight
  share disjoint intervals of a word page. This also affects non-AST vectors.
  Each vector retains its pointer and capacity. Growing a shared buffer copies
  its contents. Bulk clones and larger buffers can use standalone storage.
- Rust visitors, semantic analysis, lints, the formatter, transforms, minifier
  and printer reach the same rows through typed borrows. Most consumers still
  see the original field API. Transforms can replace an entire edge or mutate
  its target in place. There is no compact read-only tree frozen after parsing.
- Raw transfer reconstructs addresses from the page base and byte offset.
  Ordinary ESTree serialization and the lazy visitor use the same AST.
  The optional handle's null niche is checked before reading an index.

## Work still needed for a fully flat AST

1. Move page context out of each edge. Thread a store through the generated
   read and write views, detached builders, traversal ancestors and replacement
   operations. Handle moves across stores explicitly. Keep semantic IDs
   independent of physical row indices.
2. Replace the remaining inline nested nodes and handle-valued list entries
   with typed indices. Give a list a store-relative start and length. Specify
   how splicing, taking a child and editing during iteration affect live views.
3. Split spans into a parallel column. Direct field writes, mutable span
   visitors and UTF-8 to UTF-16 conversion must update that column. Source
   maps and comment attachment still need exact original ranges.
4. Move long names and synthesized text into compact shared storage, keeping
   borrowed source text and lone surrogate handling. Today strings retain
   their existing Oxc representations.
5. Regenerate bindings and revalidate the entire workspace at each transition.
   A successful compatibility run alone cannot establish that the final
   layout saves memory or improves throughput.
