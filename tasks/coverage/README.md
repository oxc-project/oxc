# Coverage tests

Run these commands from the repository root.

## External suites

Before running `just submodules` or unfiltered coverage, save any local changes
in the ignored checkouts under `tasks/coverage/`. If a required suite is missing
or empty, the [coverage loader](src/load.rs) can run `just submodules` automatically.
The [setup script](../../.github/scripts/clone-parallel.mts) runs `git reset --hard`
and `git clean -f` in **all five checkouts**, even when only one is missing.

Run this command to fetch the pinned revisions and refresh the Babel transform fixtures.

```bash
just submodules
```

| Checkout under `tasks/coverage/` | Contents                                                                         |
| -------------------------------- | -------------------------------------------------------------------------------- |
| `test262/`                       | [ECMAScript conformance tests][test262]                                          |
| `babel/`                         | [Babel][babel] parser and transform fixtures                                     |
| `typescript/`                    | [TypeScript] cases and reference baselines                                       |
| `estree-conformance/`            | [ESTree conformance fixtures](https://github.com/oxc-project/estree-conformance) |
| `node-compat-table/`             | [Node.js compatibility data](https://github.com/compat-table/node-compat-table)  |

Use `rg --no-ignore` to search the ignored suites for existing fixtures.
This example lists Test262 cases for optional chaining.

```bash
rg --no-ignore --files tasks/coverage/test262/test | rg 'optional-chaining'
```

## Filtered runs

After setup, select fixtures by path substring. A filtered parser run skips
automatic setup and reads TypeScript reference baselines only when TypeScript cases match.

```bash
just conformance parser --filter oxc-10159.js
```

Check that `parser_misc` reports one passing [positive](misc/pass/oxc-10159.js)
and one passing [negative](misc/fail/oxc-10159.js) case. A filter can match zero
cases without an error. Filtered parser runs leave coverage reports unchanged.

## Reading the reports

Round-trip suites count a case as skipped when the input cannot complete the first pass.
A valid empty output still goes through the second pass. Errors on that pass count as
failures. For TypeScript fixtures with multiple source units, a failure in any unit
takes precedence over a skip. Use `--detail` to see skipped paths and reasons.

## Development

```bash
# Default suites (just conformance). Use cargo coverage all to include runtime tests.
cargo coverage

# run a single tool against its supported conformance suites
cargo coverage parser
cargo coverage transformer
cargo coverage minifier

# Watch a filtered run
just watch -- 'cargo coverage parser --filter oxc-10159.js'

# find crash scene by turning off rayon and print out the test cases in serial
cargo coverage --debug

# Only when intentionally updating pinned suite revisions
UPDATE_SNAPSHOT=1 just c
```

<!-- Links -->

[test262]: https://github.com/tc39/test262
[babel]: https://github.com/babel/babel
[TypeScript]: https://github.com/microsoft/TypeScript
