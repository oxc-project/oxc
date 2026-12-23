# Indexed AST migration inventory

This branch is a draft. The earlier define-only experiment has been removed.
The target is the existing JS, JSX and TypeScript grammar and all its consumers.
Storage is segmented so mutable references can survive arena growth.
Each stored edge is a nonzero 32-bit ID. A borrow resolves the page and
selects one slot. Semantic NodeId remains independent.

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

## Current storage contract

The JS, TS, JSX and regular expression schemas use `ArenaRow<'a, T>` for
formerly boxed children. `RowDef` drives generated builders, layout checks,
visitors, traversal and raw transfer. The full parser constructs these edges
during parsing. There is no conversion pass. General-purpose `Box` retains
its original layout for non-AST clients.

- A handle and its optional form each occupy four bytes. An enum such as
  Expression or Statement occupies eight bytes including the discriminant.
  The low six bits select the slot. The rest identify its page. A handle
  owns exactly one slot. Moving a handle preserves the resolved address.
  Cloning creates independent slots in the destination allocator.
- RowView carries the page base only for the duration of a borrow. Mutable
  access requires an exclusive borrow of the owner. This also permits a
  detached row to move between parents without relying on a current arena.
- The process-wide directory leases keys to individual arenas. Registration
  and recycling take a mutex. Readers load a published base atomically.
  The directory has a limit of 16,777,215 simultaneous pages. Its leaves
  persist at the high-water mark. This cost is outside the parser arena.
  Reset, fixed-block rewind and drop release the keys. A raw numeric ID
  cannot be used by itself to borrow a stale or foreign slot.
- Pages use strides divisible by four up to 128 bytes with alignment at most
  eight and grow from 2 to 64 slots. Other layouts use standalone pages.
- Lists of statements, expressions, arguments and other tagged children
  are dense arrays of eight-byte tag/ID pairs. The owning list has a mutable
  vector header. Switch cases and TypeScript enum members use four-byte
  IDs in their lists. Other homogeneous lists still contain inline data.
- Small arena vector buffers of 16 to 512 bytes and alignment at most eight
  share disjoint intervals of a word page. This also affects non-AST vectors.
  Each vector retains its pointer and capacity. Growing a shared buffer copies
  its contents. Bulk clones and larger buffers can use standalone storage.
- Array, object and sequence expressions plus JSX text use out-of-line
  spans. Builders still take a Span and append it during construction.
  Eight-byte, eight-aligned range pairs use a separate append cursor from
  four-aligned tagged IDs. Like-layout values can share those pages.
  The hot rows shrink by eight bytes. The range data still costs eight
  bytes per node, plus any unused page capacity.
- Rust visitors, semantic analysis, lints, the formatter, transforms, minifier
  and printer reach the same rows through typed borrows. Most consumers still
  see the original field API. Transforms can replace an entire edge or mutate
  its target in place. There is no compact read-only tree frozen after parsing.
- Raw transfer publishes a directory of key, base offset and stride triples.
  Readers use the IDs already in the buffer. The directory stays with the JS
  buffer, so lazy reads can outlive Rust's lease and page keys can be reused.
  There is no node conversion or second tree.

## Remaining work

1. Compare an explicit per-program context in generated views against the
   shared lookup. Quantify contention during parallel parse and reclamation.
2. Move remaining inline nested nodes and homogeneous lists to typed IDs.
   Evaluate replacing mutable vector headers with start and length ranges.
3. Continue splitting spans where smaller hot rows offset the extra lookup.
   Preserve mutable access, source maps, comments and UTF-16 conversion.
4. Move long names and synthesized text into compact shared storage, keeping
   borrowed source text and lone surrogate handling. Today strings retain
   their existing Oxc representations.
5. Regenerate bindings and revalidate the entire workspace at each transition.
   A successful compatibility run alone cannot establish that the final
   layout saves memory or improves throughput.
