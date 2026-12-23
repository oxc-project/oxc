# Coding agent guides for `crates/oxc_parser`

## Testing parser behavior

Check grammar changes against the relevant specification and update `oxc_ast` if needed. Cover new syntax and diagnostic regressions with conformance fixtures.

Before adding a `misc` fixture, check whether the case is already covered by the normal `just coverage` suites. Do not duplicate coverage from Test262, Babel, TypeScript, or another existing fixture.

Use:

```text
tasks/coverage/misc/pass/
tasks/coverage/misc/fail/
```

Put valid syntax that must parse successfully in `pass/`, and invalid syntax or diagnostic regressions in `fail/`.

If the regression fixes a tracked OXC issue, name the fixture after the issue. Otherwise, choose a short descriptive name for the syntax or diagnostic category:

```text
tasks/coverage/misc/pass/oxc-10159.js
tasks/coverage/misc/fail/oxc-10159.js
tasks/coverage/misc/fail/missing-conditional-alternative.js
```

Follow the [coverage setup](../../tasks/coverage/README.md) first. Even filtered runs need the TypeScript reference baselines.

From the repository root, run both fixtures for issue 10159. Check that `parser_misc` reports one positive and one negative case passing:

```sh
cargo coverage parser --filter oxc-10159.js
```

For parser changes, run full parser conformance and check the allocation snapshots:

```sh
cargo coverage parser
just allocs
```

## When to use crate tests

Do not add parser or lexer unit tests unless the user explicitly requests them. Reserve those tests for parser API behavior, lexer internals, or implementation details that cannot be represented as a source fixture.
