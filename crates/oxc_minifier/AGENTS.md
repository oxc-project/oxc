# Oxc Minifier - AI Assistant Guide

## Mission

Build the best JavaScript minifier: smallest output, correct under our documented assumptions, reasonably fast.

## Correctness contract

Read [ASSUMPTIONS.md](./docs/ASSUMPTIONS.md) before investigating, implementing, reviewing or proposing a correctness fix.

A difference from Node, another minifier or Test262 alone does not establish a bug. Check that the original input satisfies our assumptions for each candidate, including existing commits and findings from other agents.

- If an assumption permits the difference, report it separately from correctness failures in differential tests. Exclude it from bug counts and do not add a fix, regression test or PR for it.
- If an optimization introduces a violation on input that satisfies our assumptions, investigate it as a correctness bug.

For example, the minifier may remove a `ReferenceError` caused by an existing temporal dead zone (TDZ) violation. This includes reads through closures, `typeof`, destructuring and loop bindings. Introducing a TDZ violation into previously valid code is a bug.

## Quick Reference

### Architecture

- Fixed-point iteration in `Compressor::run_in_loop`
- Arena allocation via `oxc_allocator`
- Optimizations dispatched by `src/peephole/mod.rs`
- Pass completion and incremental semantic updates in `src/compression_pass.rs`

### Key Files

```
src/
├── lib.rs              # Entry point
├── compressor.rs       # Pipeline orchestration
├── compression_pass.rs # Pass completion and semantic updates
├── traverse_context/   # Traversal, AST mutation, and ECMAScript utilities
├── state.rs            # Configuration and per-pass changes
├── symbol_state.rs     # Symbol values, metadata, and liveness
└── peephole/
│   ├── mod.rs       # Optimization dispatch
│   └── *.rs         # Individual optimizations
```

### Adding New Optimizations

1. **Research**: Study implementation in other minifiers (Terser, Closure, esbuild)
2. **Design**: Determine transformation rules and edge cases
3. **Implement**: Add to `src/peephole/` following existing patterns
4. **Hook up**: Add to traversal in `peephole/mod.rs`
5. **Test**: Add comprehensive tests
6. **Measure**: Check size impact with `just minsize`
7. **Validate**: Run conformance with `cargo coverage`

### Testing Commands

Add regressions to the matching suite under `tests/`. Use `ecmascript/` for ECMAScript operations, `peephole/` for optimizations, `mangler/` for name mangling and `node_ids/` for node identity checks.

```bash
just test           # Unit tests
just minsize        # Size benchmarks (PRIMARY METRIC)
cargo coverage      # Conformance tests
pnpm --filter "./napi/minify" --filter "./napi/transform" run build-test
pnpm --dir tasks/e2e test # End-to-end tests
just ready         # Optional broad integration checkpoint
```

Before selecting verification checks, read the [verification guidance](../../.agents/verification.md).

### Common Patterns

#### Optimization Structure

```rust
pub fn optimize_something<'a>(expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
    // Check if optimization applies
    if !can_optimize(expr, ctx) {
        return;
    }

    // Apply transformation
    let new_expr = create_optimized_form(ctx);
    ctx.replace_expression(expr, new_expr);
}
```

#### Semantic bookkeeping checklist

`Scoping` is built once and updated incrementally, so every rewrite must keep it
in sync. See [Semantic Bookkeeping](./docs/CORRECTNESS.md#semantic-bookkeeping)
for the reasoning.

- **Write semantic data only through `ctx` helpers.** `scoping_mut()` is private
  to `traverse_context`. Code inside it must still go through the helpers that
  update the pass journal and the usage table, never call `Scoping`'s reference,
  flag or declaration mutators directly.
- **Replace through `ctx`.** Use the typed `ctx.replace_*` helpers to replace a
  slot. They record the discarded references and direct `eval` calls, and request
  another pass. To build the replacement from the old node, use
  `replace_expression_with` or `replace_statement_with`.
- **Signal every change.** An in-place edit that keeps all subtrees (an operand
  swap or field flip) must call `ctx.notice_change()`. Without it, the loop can
  stop before the fixed point: optimizations are missed and `--twice` changes the
  output.
- **Drop what you discard, on every path.** Before a subtree is lost outside a
  `replace_*` helper, report it with `ctx.drop_expression`, `drop_statement`,
  `drop_variable_declarator`, `drop_switch_case` or `drop_class_element`. This
  covers `Vec` `pop`/`remove`/`drain`/`truncate`/`retain`, `field = None`,
  `mem::replace`, and parts a `replace_*_with` closure leaves out of its result.
  Don't report nodes moved into the result. `notice_change()` alone doesn't update
  references. Debug builds catch a missed drop with the under-prune guard; release
  builds silently keep the dead references, which blocks later removals.
- **Move identifiers; don't clone them.** A moved `IdentifierReference` keeps its
  `ReferenceId` and needs no bookkeeping. `clone_in` sets `reference_id` to
  `None`: counts don't see the copy, and the next `reference_id()` call panics.
  `clone_in_with_semantic_ids` aliases the id. When the output needs another
  reference, mint it with `ctx.create_read_reference` or build the identifier
  with `ctx.new_read_identifier`; both set `Read` and count it in the usage
  table. Raw-flag reference constructors are private to `traverse_context`.
- **Set assignment operators through `ctx`.** A moved reference keeps its
  `ReferenceFlags`, so a rewrite that makes an assignment also read its target
  (`x = x + y` → `x += y`, `x == null && (x = y)` → `x ??= y`) must add `Read`.
  Use `ctx.set_assignment_operator` instead of writing `expr.operator`, and
  `ctx.new_assignment_expression` instead of `Expression::new_assignment_expression`.
  They add `Read` and record the member-write hazard for member targets. A target
  left write-only lets a later pass delete the assignment; the debug oracle's
  reference-flags check fails on it in tests. The oracle doesn't check the
  member-write hazard, so for a member target (`o.x = o.x + 1` → `o.x += 1`) a
  raw write is caught only by output tests such as
  `test_drop_write_only_property_assignments_by_default`.
- **Only over-approximate within a pass.** Until the pass completes, a symbol may
  look more used than it is, never less. Don't delete references or clear flags
  mid-pass; the drop helpers update the usage table, which is exact at all times.
- **Read cross-pass facts through tracked queries.** Tree-shake-only mode runs
  another pass only when a fact a decision read has changed since (see
  [Demand-driven passes](./docs/CORRECTNESS.md#demand-driven-passes)). Query
  `Scoping` references with the `ctx.scoping_*` helpers, not `ctx.scoping()`.
  A new fact that carries over between passes needs read tracking or explicit
  invalidation, and a rewrite that only an exited child enables must happen in
  place or explicitly request another pass in that mode. Debug builds check
  this by running the skipped pass.
- **Don't** create symbols or function declarations, move a reference into a
  different owning function, make a dead function reachable, or form a direct
  `eval`. Function liveness relies on these (see the transform contract in
  `src/symbol_liveness/mod.rs`).

If a raw slot write is required because no typed helper exists, record discarded
subtrees, call `ctx.notice_change()`, and explain why.

#### Traversal Hook

```rust
// In peephole/mod.rs
// Within impl<'a> Traverse<'a> for PeepholeOptimizations
fn exit_expression(&mut self, expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
    match expr {
        Expression::BinaryExpression(_) => {
            Self::optimize_binary(expr, ctx);
        }
        // ... other cases
    }
}
```

### Size Optimization Tips

- Always prefer shorter syntax (`!0` over `true`)
- Combine related operations
- Remove all redundancy
- Fold constants aggressively
- Eliminate dead code completely
- Use comma operators for sequences
- Prefer operators over keywords

### Performance Tips

- Minimize AST traversals
- Use arena allocation (`ctx.ast`)
- Batch related transformations
- Early exit when possible
- Check side effects early

### Common Pitfalls to Avoid

1. **Side Effects**: Always check `may_have_side_effects()`
2. **Scope Issues**: Use `scoping()` for variable lookups
3. **Evaluation Order**: Preserve execution order
4. **Edge Cases**: Test with `NaN`, `Infinity`, `-0`, etc.
5. **Unsupported Syntax**: Do not add or imply support for TypeScript, TSX, or JSX syntax.
   These inputs must be transformed to plain JavaScript before minification.
6. **Parentheses**: The parser can preserve parentheses (`preserve_parens: true`).
   `Normalize` removes `ParenthesizedExpression` nodes before the peephole passes,
   so match expressions directly in those passes without calling
   `get_inner_expression()` or `without_parentheses()`.

### Debugging

```bash
# Debug conformance failures
cargo coverage minifier --debug

# Test single file
cargo run -p oxc_minifier --example minifier -- test.js

# Test idempotency
cargo run -p oxc_minifier --example minifier -- test.js --twice
```

### Key Utilities in `traverse_context/`

- `eval_binary()` - Evaluate binary expressions
- `value_to_expr()` - Convert constant to AST node
- `is_expression_undefined()` - Check for undefined
- `expr_eq()` - Compare expressions
- `scoping()` - Access scope information
- `ast` - AST builder

### Development Flow

1. **Find optimization opportunity**
   - Check minsize benchmarks
   - Study other minifiers
   - Look for patterns in real code

2. **Implement safely**
   - Follow existing patterns
   - Handle all edge cases
   - Preserve semantics

3. **Test thoroughly**

   ```bash
   cargo test -p oxc_minifier
   cargo coverage
   just minsize
   ```

4. **Document clearly**
   - Add comments explaining the optimization
   - Document any assumptions
   - Add examples in tests

### AST Manipulation

```rust
// Use TakeIn for moving nodes. Report any part of the old tree that is
// discarded rather than moved with `ctx.drop_*` (see the checklist above).
use oxc_allocator::TakeIn;

let moved = node.take_in(ctx);

// Use arena for allocations
Expression::new_boolean_literal(span, true, ctx);

// Check node types
if let Expression::BinaryExpression(e) = expr {
    // work with binary expression
}
```

### Remember

- Size is the primary goal
- Correctness is non-negotiable
- Document assumptions clearly
- Test with real-world code
- Learn from other minifiers

## Pull request guidance

Follow the shared [PR writing skill](../../.agents/skills/pr-writer/SKILL.md) for titles and descriptions.

For the before-and-after example in the PR description, capture the outputs with the minifier example. Save the input outside the repository and run the example before making the change:

```sh
cargo run -p oxc_minifier --example minifier -- /tmp/repro.js --nospace
```

Keep the printed JavaScript as the before output, apply the change, and run the same command again for the after output. The example compresses by default; add `--mangle` when the case needs identifier mangling. State the options used and keep them identical between runs. For readable output, omit `--nospace` from both runs; measure byte counts with `--nospace` enabled.
