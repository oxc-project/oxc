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

### Revisiting function bodies

The first peephole pass visits everything. Later passes use `src/revisit.rs` to
visit only the functions that can still change, and the path from the root to
them:

- A function whose code changed (`record_ast_change`, which the `ctx` helpers
  call). This is the default, because a missed revisit makes the output unstable,
  while an unnecessary one only takes time.
- The function that declares a symbol, when the symbol lost a reference. The
  functions that use it are visited too if the counts crossed a limit that a
  transform depends on, such as one read left (`ReferenceCounts::limits`).
- The functions that read a symbol when more is known about its value than in any
  earlier pass (`ValueKnowledge`), unless they read it after that in the same pass.
  Knowledge only increases, so this can't go on forever.
- The callers of a function with a new summary.

A dropped direct `eval`, a removed redeclaration, or newly dead functions force a
full pass. Tree shaking always traverses the whole tree.

Most changes in the first pass are final. `record_settled_ast_change` is for
those that can't enable another transform in code that the pass already left, so
that the next pass can skip the function. Handlers run when the traversal leaves
a node, so everything around the change still sees it, and symbols are tracked
separately. `obj["a"]` → `obj.a` and joining declarations are settled. Building a
new expression inside the result usually isn't, because its own handler doesn't
run. Joining an assignment to a local into a sequence isn't either, because the
next pass can collapse it into the read after it.

During a skip, the mutable traversal sees an empty statement list until the
matching body exit restores it. The scope remains marked for the rest of the
pass. Before treating a binding as not yet referenced, `has_seen_reference`
also checks for references owned by already skipped scopes. This relies on the
same reference-ownership invariant as function liveness. Private names have no
symbol IDs, so in programs with private uses we still visit bodies inside a
class to collect those uses. Any new cross-function fact needs equivalent
invalidation or bookkeeping.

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
no direct `eval` appears after deadness is published. Nothing checks a missed
change signal yet, so cover that with tests and `--twice`.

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
