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
  The low 16 bits are a word offset, the high 16 a slab key. Each
  owner names one interval. Moves preserve addresses. Cloning creates
  independent slots in the destination allocator.
- The allocator appends directly to three streams of four-byte words.
  Eight-aligned payloads, strides requiring four-byte alignment only and
  eight-byte range pairs have separate cursors. Values of different sizes
  can share a slab. Each slab grows the capacity available for subsequent
  rows up to 256 KiB. Existing borrows stay valid during growth. Oversized,
  zero-sized and over-aligned values get individual entries.
- RowContext borrows the allocator's store for reads and writes. It needs a
  live typed owner to access a slot. The common high byte indexes an embedded
  256-entry table. Other high bytes select leaves in a sparse local index.
  The table belongs to the arena even when programs span multiple slabs.
  Slots are published atomically because the owner can append new slabs
  while a detached child is borrowed on another thread.
- Implicit dereferences, empty contexts and actual cross-arena moves still
  use a process-wide atomic base lookup. Recovering a context from a detached
  owner uses a separate registry. Each slab takes a lease under a mutex.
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
  accept a context. Generated span reads and writes and semantic ID reads
  can use the same context. The parser's comment pass, semantic counting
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
  64-bit platforms. Each range still needs eight bytes in its own stream.
  Builders take spans, and generated readers flatten them into ESTree.
- Rust visitors, semantic analysis, lints, the formatter, transforms, minifier
  and printer reach the same rows through typed borrows. Most consumers still
  see the original field API. Transforms can replace an entire edge or mutate
  its target in place. There is no compact read-only tree frozen after parsing.
- Raw transfer publishes a directory of slab key and base offset pairs.
  Readers use the IDs already in the buffer. The directory stays with the JS
  buffer, so lazy reads can outlive Rust's lease and page keys can be reused.
  There is no node conversion or second tree.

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
