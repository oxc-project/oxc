# Coding agent guides for `crates/oxc_transformer`

## Supported output target

Oxc Transformer lowers modern JavaScript to ES2015 (ES6) syntax. It does not
generate complete ES5 output, and `es5` is rejected as a target.

A target for an older runtime may still enable the transforms Oxc implements,
but the result is not guaranteed to run in a pre-ES2015 environment. Before
treating target-dependent behavior as a regression, verify that public target
selection can produce the transform combination. Conformance fixtures that
enable plugins directly may create unsupported combinations.

## Working with transforms

Inspect the input AST and follow the existing `Traverse` visitors. When replacing nodes, check ownership and use the transform's arena for new nodes.

## Testing transformer behavior

Use transform conformance fixtures for output regressions. Cover the input shapes affected by the transform, including cases that should stay unchanged.

Use:

```text
tasks/transform_conformance/tests/<transform-name>/test/fixtures/<case-name>/
```

Each fixture normally contains:

```text
input.js
output.js
```

Use `input.ts`, `input.tsx`, or `input.jsx` when the regression depends on TypeScript or JSX syntax. The transform options are usually inherited from the nearest `options.json`.

Run a focused fixture with:

```sh
cargo run -p oxc_transform_conformance -- --filter <transform-name>/test/fixtures/<case-name>
```

Run all transform conformance tests with:

```sh
cargo run -p oxc_transform_conformance
```

For fixtures with an `exec.js` runtime assertion, use `just test-transform`, which adds `--exec` automatically.

```sh
just test-transform --filter <transform-name>/test/fixtures/<case-name>
```

Run `cargo coverage transformer` to check the transformer against the [external conformance suites](../../tasks/coverage/README.md).

## OXC-specific regressions

When the case is OXC-specific, put it under that transform's local `oxc` fixture group:

```text
tasks/transform_conformance/tests/<transform-name>/test/fixtures/oxc/<case-name>/
```

For example, optional chaining regressions belong under:

```text
tasks/transform_conformance/tests/babel-plugin-transform-optional-chaining/test/fixtures/oxc/<case-name>/
```

with:

```text
input.js
output.js
```

or `input.ts` if the case depends on TypeScript syntax. The shared optional chaining options live in:

```text
tasks/transform_conformance/tests/babel-plugin-transform-optional-chaining/test/fixtures/oxc/options.json
```

## When to use crate integration tests

Use `crates/oxc_transformer/tests/integrations/` for transformer API behavior, target selection, helper loading, or cross-cutting Rust harness coverage. Run `cargo test -p oxc_transformer` from the repository root.

Do not add ordinary transform output regressions there when a `tasks/transform_conformance` fixture can cover the behavior.

## Pull request guidance

Follow the shared [PR writing skill](../../.agents/skills/pr-writer/SKILL.md) for titles and descriptions.

For the before-and-after example in the PR description, capture the outputs with the transformer example. Save the input outside the repository and run the example while the bug still reproduces:

```sh
cargo run -p oxc_transformer --example transformer -- /tmp/repro.ts --target es2015
```

Use its `Transformed:` block as the before output, apply the change, run the same command again, and use the new block as the after output. If you no longer have the original checkout, run it in a detached worktree of the parent commit (`git worktree add --detach /tmp/oxc-parent <parent-commit>`); that checkout builds in its own `target/` directory.

State the target and any other transform options used. For runtime bugs, add a conformance fixture with an `exec.js` assertion and run it with `--exec`. State the fixture's `options.json` when the result depends on it.
