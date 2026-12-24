# Indexed AST migration inventory

This branch is a draft. The earlier define-only experiment has been removed.
The target is the existing JS, JSX and TypeScript grammar and all its consumers.
Storage is segmented so mutable references can survive arena growth.
Each indexed edge is a nonzero 32-bit ID. A program view checks the
owner and computes a local word offset. Semantic NodeId remains independent.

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
  The low 16 bits are a word offset, the high 16 a slab key. Each
  owner names one interval. Moves preserve addresses. Cloning creates
  independent slots in the destination allocator.
- The normal parser reserves one contiguous stream on a fresh arena.
  The estimate uses 3.5 bytes per source byte for TS and 5 for JS, capped
  at 8 MiB. Reservations below 256 bytes are skipped. Sparse files can
  leave unused space, and dense input may overflow. These are heuristics.
- A borrowed RowContext binds a live ArenaRow owner to a LocalKey by
  subtracting the region origin and checking the word offset. A successful
  bind uses a single base with no table lookup or atomic load, even across
  export pages. The key is private and cannot be used to access an arbitrary
  arena. A RowView borrows the edge. Writes require an exclusive edge borrow.
  The owner itself still includes a globally leased address, which makes
  detached moves possible at a cost.
- Overflow and unreserved arenas use separate cursors for eight-aligned
  payloads, four-byte strides and range pairs. Slabs grow up to 256 KiB.
  Existing borrows stay valid. Oversized, zero-sized and over-aligned
  values get individual entries. A sparse, lazily allocated local index
  publishes overflow bases atomically for concurrent reads.
- Implicit dereferences, empty contexts and actual cross-arena moves still
  use a process-wide atomic base lookup. Recovering a context from a detached
  owner uses a separate registry. A mutex protects the lease bitmap.
  A program claims a run for its initial stream and leases overflow pages
  individually. If fragmentation prevents a run it falls back to slabs.
  Reset, fixed-block rewind and drop return leases. The limit is 65,535
  live slabs across all allocators, including partially occupied slabs.
  The new layout can use more keys per program than the former page scheme.
  A local leaf uses 2 KiB on 64-bit systems. Tables and lease lists are
  retained across resets, outside the arena byte counts but included in RSS.
- Expression, Statement and both assignment target enums expose the owning
  directory and a storage key. The parser uses the key to track the primary
  expression for pure comments. The key cannot be used to retrieve a node.
  Program construction needs no finalization.
- Visit, VisitMut, VisitJs, VisitJsMut and both mutable traversal engines
  accept a context. Generated span reads and writes and semantic ID access
  share the contextual dispatch, including enum ID writes. The parser's comment pass, semantic counting
  and construction, transforms, minifier, codegen and rule visitors pass it
  through. Handwritten field access and visitors without an override can
  still fall back to detached resolution.
- Formatter AstNode views propagate the borrowed directory through variant
  dispatch, parentheses checks, child fields and list iterators. This makes
  each view larger, including links allocated during long chain formatting.
  Some handwritten utilities still access the underlying AST directly.
- The linter reuses a resolved MemberExpressionKind for method checks,
  React, regular expressions and promise checks. Sibling searches in three
  Unicorn rules now use the source order of parsed statement lists. That
  search assumption does not apply to transformed or reordered trees.
- Lists of statements, expressions, arguments and other tagged children
  are dense arrays of eight-byte tag/ID pairs. The owning list has a mutable
  vector header. Switch cases, TypeScript enum members, interface heritage,
  class implements clauses, type parameters, import attributes and template
  elements use four-byte IDs. Other homogeneous lists,
  including function parameters and variable declarators, remain inline.
- Small arena vector buffers of 16 to 512 bytes and alignment at most eight
  share disjoint intervals of a word page. This also affects non-AST vectors.
  Each vector retains its pointer and capacity. Growing a shared buffer copies
  its contents. Bulk clones and larger buffers can use standalone storage.
- Array, object, sequence and template expressions, JSX text, TypeScript
  template literal types and type parameter declarations and instantiations
  store their ranges separately. Their hot rows shrink by eight bytes on
  64-bit platforms. Each range still needs eight bytes. The primary stream interleaves these
  allocations with ordinary payloads.
  Builders take spans, and generated readers flatten them into ESTree.
- Rust visitors, semantic analysis, lints, the formatter, transforms, minifier
  and printer reach the same rows through typed borrows. Most consumers still
  see the original field API. Transforms can replace an entire edge or mutate
  its target in place. There is no compact read-only tree frozen after parsing.
- Raw transfer publishes a directory of slab key and base offset pairs.
  Readers use the IDs already in the buffer. The directory stays with the JS
  buffer, so lazy reads can outlive Rust's lease and page keys can be reused.
  There is no node conversion or second tree.

## Compiler inventory

Removing Deref and DerefMut in a disposable checkout stopped the build at
the span traits. After adapting those, regular expression code alone had
51 errors. To include downstream consumers, I counted direct calls to
Deref, DerefMut, AsRef and AsMut on ArenaRow in Rust 1.100.1 check-profile
MIR with source spans across 26 library targets. This is a static sample.
Generic helpers, tests, feature combinations and call frequencies require
separate analysis.

The sample found 14,994 calls, including 5,913 in the linter, 1,950 in the
minifier, 1,230 in the transformer and 1,042 in the React compiler. Changing
generated span and semantic identity access reduced the AST crate from
2,817 to 289 calls. The four generated visitor implementations fell from
eight to zero. A default context can still use global lookup, so these
counts do not measure the number of eliminated runtime lookups.

## Remaining work

1. Remove implicit global resolution in handwritten APIs. Retain correct
   moves, detached owners and mixed-arena trees. Address the lease limit,
   per-slab synchronization, slab tail waste and small-file metadata costs.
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
