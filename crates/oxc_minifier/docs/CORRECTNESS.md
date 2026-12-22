# Correctness Guarantees

## Our Commitment

The Oxc minifier aims to preserve JavaScript behavior under the
[documented assumptions](./ASSUMPTIONS.md). Tests provide regression coverage;
they do not prove correctness for every program.

## Validation Infrastructure

### Conformance Testing

`cargo coverage minifier` runs compression/code-generation idempotency checks on
selected test262 and Babel cases. The test262 runner skips parse-negative and
`noStrict` cases; the Babel runner skips expected failures and TypeScript sources.
The minifier has no TypeScript conformance suite or type-aware transformations.
Transform TypeScript, TSX, and JSX to JavaScript before minification.

Run conformance tests:

```bash
# Run all conformance tests
cargo coverage

# Run minifier conformance tests (test262 and Babel)
cargo coverage minifier

# Debug mode
cargo coverage minifier --debug

# Filter by test file path
cargo coverage minifier --filter "path/to/test.js"
```

### Size Tracking

Track compression performance:

```bash
# Update size benchmarks
just minsize

# Compare with esbuild
# See tasks/minsize/minsize.snap for results
```

### Runtime Testing

`cargo coverage runtime` runs eligible test262 cases through codegen, transformer,
and minifier pipelines and executes the outputs with Node.js (>= 22).
`tasks/e2e` also contains Node.js runtime tests for the transformer and minifier.
Idempotency alone does not establish behavioral equivalence.

### Semantic Preservation

Within the documented assumptions, optimizations are intended to preserve:

- Variable scoping and bindings
- Execution order and side effects
- Exception behavior
- Async/await/generator semantics
- All observable behavior

## Edge Cases Handled

### Temporal Dead Zones (TDZ)

Code must not violate a TDZ. Preserving the resulting `ReferenceError` is not
guaranteed; see [No TDZ Violation](./ASSUMPTIONS.md#no-tdz-violation).

```javascript
// Outside the minifier's assumptions: this code violates the TDZ.
{
  console.log(x); // ReferenceError
  let x = 1;
}
```

### Sparse Arrays

```javascript
// Preserves sparse array behavior
const arr = [1, , 3];
arr.length; // 3
1 in arr; // false
```

### BigInt Operations

```javascript
// Maintains BigInt semantics
1n + 2n; // 3n
1n + 2; // TypeError
```

### Property Descriptors

```javascript
// Respects property descriptors
Object.defineProperty(obj, "prop", {
  writable: false,
  value: 1,
});
```

### Iterator/Generator Protocols

```javascript
// Preserves iteration semantics
function* gen() {
  yield 1;
  yield 2;
}
```

### Type Coercion

Constant evaluation and side-effect analysis use `oxc_ecmascript` conversions,
subject to the documented assumptions about coercion purity and exceptions:

- String coercion (`ToJsString`)
- Number coercion (`ToNumber`)
- Boolean coercion (`ToBoolean`)
- Symbol handling
- Object to primitive conversion

## Testing Strategy

### Unit Tests

Located in `crates/oxc_minifier/tests/`:

```bash
cargo test -p oxc_minifier
```

### Integration Tests

Real-world code testing:

```bash
# From the repository root, build the bindings first
pnpm --filter "./napi/minify" --filter "./napi/transform" run build-test
pnpm --dir tasks/e2e test
```

### Idempotency Testing

The conformance runner checks whether a second compression produces the same
output. The example can also report whether a particular input is idempotent:

```bash
cargo run -p oxc_minifier --example minifier -- test.js --twice
```

## Semantic Bookkeeping

Rebuilding semantics after every peephole pass would repeat a full analysis of
the program each time. Instead, `Scoping` is built once, and each pass records
what it changed in `PassChanges` (`src/state.rs`):

- removed references;
- dropped direct `eval` calls;
- dropped declarations of redeclared symbols.

The `ctx.replace_*` and `ctx.drop_*` helpers fill this
journal (the checklist is in [AGENTS.md](../AGENTS.md#semantic-bookkeeping-checklist)).

When an IIFE body moves into its caller, `ctx.dissolve_iife_scope` immediately
clears `Function` and `Arrow` on the former wrapper's scope. Moved references
keep their scope IDs and usage counts, but later checks in the same pass no
longer see a function boundary that is absent from the AST.

### Facts may only over-approximate within a pass

Removals are applied only when a pass completes (`flush_pass_changes` in
`src/compression_pass.rs`). Until then, every semantic fact errs toward "more
used":

- a dropped reference stays in its symbol's resolved-reference list, so
  `Scoping`-based checks such as `symbol_is_unused` still count it;
- a value's writes (`SymbolState::references`) keep a dropped write until the
  next pass;
- a newly minted reference joins that list at once;
- reference flags are only ever added;
- `ScopeFlags::DirectEval` stays set until the flush re-derives it from the live
  `eval` calls;
- a dropped redeclaration stays recorded until the flush prunes it.

The one exception is the usage table (`SymbolState::usage`): the drop helpers
remove a dropped reference from it at once, so a single-use or unused check
later in the same pass sees it. It never drops below the references still in
the AST.

Over-approximation is always safe: a symbol that looks more used than it is only
keeps code that a later pass can still remove. Under-approximation is wrong code.
If a reference or a `Read` flag disappears while the code that reads the symbol
is still live, a later rewrite may remove the declaration or assignment it reads.
This is why a rewrite must not delete references or clear reference flags
mid-pass, and must add `Read` when it turns a plain assignment into a compound one.

### The flush makes facts exact

At the end of Normalize and of every peephole pass, the flush:

1. removes the journaled references from every resolved-reference list;
2. if a direct `eval` was dropped, recomputes `DirectEval` from the live calls;
3. prunes dropped redeclarations;
4. reruns function liveness when its inputs changed.

After the flush, `Scoping` matches the AST and the usage table again, and the
next pass starts from exact facts. Apart from the usage table, the pass that
made the change never sees the smaller counts. A rewrite that is only possible
once a symbol is less used waits for the next pass, which the helpers request.

Two failure modes follow:

- **A missed drop** leaves a dead reference counted forever. The output is still
  correct but larger, because the symbol never looks unused.
- **A missed change signal** ends the loop before the fixed point. The output is
  correct but not fully minified, and a second run (`--twice`) changes it.

### Demand-driven passes

In full mode, any recorded AST change asks for another pass. Tree-shake-only
mode (`CompressOptions::dce()`) asks for one only when that pass could decide
something differently (`run_peephole_pass` in `src/compression_pass.rs`):

```text
needs_another_pass = newly_dead || (revisit_requested && revisit_is_demanded)
```

`revisit_is_demanded` (`src/state.rs`) holds when the flush prunes a
declaration or recomputes `DirectEval`, when a rewrite asked for a pass
explicitly, or when a symbol fact that some decision read during the pass
changed after the read. Reads of the `DirectEval` flag are not recorded, so any
dropped direct `eval` call counts. `FactReads` in
`src/symbol_state.rs` records the reads in per-symbol `Cell` bits:

- `SymbolState::value`, `usage` and `function_summary` mark the symbol as
  queried. If a dropped reference later moves the symbol's
  `ReferenceCounts::bucket` (unused, reads and writes capped at two, only
  member-write-target reads), the read is stale. If the function summary gets
  stronger after it was read, the read is stale as well.
- Reads of counts that still include this pass's drops (`SymbolState::references`
  and `Scoping`'s reference lists, which the flush prunes) are compared with
  the state after the flush. A count-only read (`ctx.symbol_is_mutated`,
  `scoping_symbol_is_unused`, `scoping_reference_ids_for_count`,
  `scoping_references_for_writes`) is stale if the bucket at the end of the
  pass differs from the one at its start. A read that inspects individual
  references (`ctx.scoping_reference_ids`, `scoping_references`: their scopes,
  flags or exact number) is stale if any of them was dropped.
- A newly minted reference never makes a read stale, because seeing fewer
  references than there are never enables an optimization. A re-flag can enable
  one (only member-write-target reads left), so it counts as a drop.
- Facts about a binding that left the AST with a dropped subtree no longer
  drive a decision, unless `KeepVar` declares the binding again.

A rewrite that only becomes possible after an ancestor or sibling already
exited is a decision with no fact read. In tree-shake-only mode it must either
be applied in place or explicitly demand another pass:

- function and variable declaration statements recompute their function
  summaries on exit when their subtree changed;
- an argument inlined into an already exited `new` expression rechecks whether
  the expression is pure;
- `remove_unused_expression` repeats until the expression stops changing;
- a statement spliced from a block into its parent list, or created by the list
  rewrite, is minimized again as part of that list;
- a fold that produces a block or a sequence applies that node's own exit fold;
- a declaration retries single-use inlining when its first declarator was
  inlined or removed, because the preceding statement is now adjacent. A
  declarator removed after inlining ran asks for a pass if the one before it is
  read once, or if a bare declaration now precedes its first assignment;
- a value that only the next pass will know asks for that pass if the binding
  still has reads: a single-use value inlined into an initializer makes it
  constant, a nested `var` moves to the body, or `KeepVar` leaves a bare `var`,
  which is `undefined`;
- anything else that leaves an exited node foldable calls
  `MinifierState::request_late_rewrite`, which runs one ordinary follow-up pass
  with the normal ancestor stack. Examples are a constant inlined into an
  exited operator or condition, a removed switch case and a dropped `?.`.
  Ordinary statement-list cleanup does not request a pass by itself.

One case is not covered: a `var` whose constant is withheld because side effects
precede it. If the pass removes those side effects, the next pass could use the
constant, but nothing asks for it. The missed fold is safe, and debug builds
report it.

Full mode keeps the broad rule. Its size rewrites fold parents with already
exited children (`a++, a === 6` → `++a === 6`, string concatenation,
`==` → `===`), and no fact read records those.

Any new cross-pass fact that a peephole decision reads needs the same
treatment: record the read and the change that makes it stale, or invalidate
it explicitly. Peephole code must query `Scoping` references through the
`ctx.scoping_*` helpers in `src/traverse_context/ecma_context.rs`, never through
`ctx.scoping()` directly.

### Debug checks

Debug builds run a semantic oracle (`src/semantic_oracle.rs`) after every pass
flush. One walk of the live program checks that scoping matches it: every live
identifier has a reference id, no live reference is pruned, no pruned reference
is still listed, references in read or write positions carry the matching flags
and only member write targets carry `MemberWriteTarget`, live direct `eval`
calls keep their scope flags, and the recorded redeclarations match the live
declarations in both directions, and the usage table holds each symbol's
resolved-reference counts. These checks cover bookkeeping, not arbitrary runtime
equivalence.

A failure names the pass being flushed (Normalize or peephole pass N), the span
of the offending node, and the `ctx` helper call that last minted, re-flagged or
dropped the reference. The helpers in `src/traverse_context/ecma_context.rs`
record their caller through `#[track_caller]` (see `src/oracle_journal.rs`), so
when a peephole function wraps a helper, the message points at the line inside
the wrapper.

Function liveness also asserts that no dead function becomes reachable and that
no direct `eval` appears after deadness is published.

In tree-shake-only mode, when the demand-driven rule ends the loop after a pass
that changed the AST, debug builds run one more pass and assert that it changes
nothing and finds no newly dead function
(`debug_assert_skipped_pass_is_idle`). A failure lists the call sites that
recorded both passes' changes. Full mode has no such check for a missed change
signal, so cover that with tests and `--twice`.

## Known Limitations

The minifier makes certain assumptions (see [ASSUMPTIONS.md](./ASSUMPTIONS.md)) that are true for standard JavaScript but may not hold for unusual code patterns.

## Bug Reporting

If you find correctness issues:

1. **Minimize the test case**: Find the smallest code that reproduces the issue
2. **Verify assumptions**: Check if code violates documented assumptions
3. **Test with other minifiers**: See if issue is common
4. **File an issue**: Include:
   - Original code
   - Minified output
   - Expected behavior
   - Actual behavior

## Continuous Validation

Check the current [CI workflow](../../../.github/workflows/ci.yml) for
configured checks. Choose local verification using the repository's
[verification guidance](../../../.agents/verification.md).
