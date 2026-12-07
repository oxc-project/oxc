# Coding agent guides for `apps/oxfmt`

Oxfmt is the integration layer that dispatches between the Rust formatters built on `oxc_formatter_core` and Prettier.

## Overview

The `oxfmt` implemented under this directory serves several purposes.

- JS/Rust hybrid CLI using `napi-rs`
  - Full feature set like CLI, Stdin, LSP, and more
  - Format many languages with embedded language formatting support like Prettier
  - Entry point: `src-js/cli.ts` which uses `run_cli()` from `src/main_napi.rs`
  - Build with `pnpm build`
- Pure Rust CLI
  - Limited feature set, CLI usage only, no LSP, no Stdin support
  - Formats only languages which we rewrite formatter in Rust
  - Entry point: `main()` in `src/main.rs`
  - Build with `cargo build --no-default-features`
- Node.js API using napi-rs
  - Caller-supplied options, no config discovery
  - Entry point: `src-js/index.ts` which uses `format()` from `src/main_napi.rs`
  - Build with `pnpm build`

Cross-cutting behavior is applied through several entry points:

- CLI: `src/cli/walk_runner.rs` and `src/cli/walk.rs`
- Stdin: `src/cli/stdin_runner.rs`
- LSP: `src/lsp/server_formatter.rs`
- NAPI direct-document API: `src/api/format_api.rs`
- NAPI `textToDoc()` API for `prettier-plugin-oxfmt`: `src/api/text_to_doc_api.rs`

Check the relevant path before assuming that behavior is shared across entry points.

### Platform considerations

Oxfmt is built for multiple platforms (Linux, macOS, Windows) and architectures.

When working with file paths in CLI code, be aware of Windows path differences:

- Use `std::path::Path` / `PathBuf` instead of manual string manipulation with `/`
- Be cautious with path comparisons and normalization across platforms
  - Avoid hardcoding `/` as a path separator; prefer `Path::join()`
  - Windows uses `\` as a path separator and has drive letter prefixes (e.g., `C:\`)

## CLI implementations

Oxfmt shares code with Oxlint (`apps/oxlint`) regarding its CLI implementation.

- Rust implementation: `crates/oxc_config`
- JS implementation: `apps/shared`

### Ignore architecture

Ignore handling is intentionally split across entry points.
Use the entry-point map above; keep detailed behavior and rationale next to the relevant implementation and tests.

The stable distinction is:

- Formatter-owned ignores control formatting eligibility where the entry point supports them
  - These include `.prettierignore`, CLI `--ignore-path`, `!` patterns and config `ignorePatterns`
  - They exclude an explicitly requested document
- Git-derived ignores scope filesystem discovery
  - `.gitignore` and `.git/info/exclude`
  - They do not exclude an explicitly requested document

## Formatter implementations

Oxfmt utilizes different implementations depending on the file extension and filename:

- Tier 1: Rust implementations using `oxc_formatter`, `oxc_formatter_json`, etc found in this repository
- Tier 2: Delegations to Prettier via NAPI-JS calls (e.g., for MDX or Handlebars)
- Tier 3: Delegations to Prettier that require additional Prettier plugins (e.g., for Svelte, Astro)

NOTE: Rust written formatters never fall back to Prettier, since they exist to reduce the dependency on Prettier.

### Divergence vs Prettier

Known divergences live in DIVERGENCES.md (embedding / dispatch layer only); single-language ones live in the owning crate's.

- `conformance/fixtures/` (committed): oxfmt's own fixtures, the spec of its output, never compared with Prettier
  - Every oxfmt-layer formatting result goes here: divergence pins (minimal repros), embedding and dispatch, oxfmt-only options (`insertFinalNewline`, ...);
    single-language results go to the owning crate's `tests/fixtures/`
  - A topic dir (`js-in-vue/`) holds its default case, a subdir named after its options (`semi-false/`) the rest, with its own `options.json`
  - `conformance/run_fixture.ts` records each as `<fixture>.snap.md` next to it, under every option set of its nearest `options.json` (an array of oxfmt options, `[{}]` when none)
  - Each is also checked for idempotency and its CRLF / CR / BOM variants; with `endOfLine` set, the output shows its line endings (`<CRLF>` etc.)
  - Unlike the crate harness, no `printWidth` row is added, and a format error is recorded, not asserted
- `conformance/externals/` (gitignored, `download-externals`): the regression net against Prettier, failures tracked and classified
  - `conformance/run_prettier.ts` compares Prettier's own test suite with its committed jest snapshots, so Prettier never runs
    - Its `PARSERS` table maps a Prettier parser to the filename oxfmt routes to that language, parsers not listed are not run
    - Each input runs under its spec's own options only, and is also checked for idempotency and its CRLF / CR / BOM variants
  - `conformance/run_live.ts` compares with Prettier run on the spot
    - A category's `projects` (real-world repositories) are compared on Prettier's output of each file, the code a Prettier user hands over,
      so the divergences that keep what was written do not fire in bulk; its `suites` (the plugins' test suites) stay as written, raw shapes are their job
  - Both name a file as its report prints it (its path under `conformance/`, `<dir>/snippet: <title>` for a snippet), as `DIVERGENCES.md` lists it in `Conformance:` lines (`conformance/shared.ts`), and fail on a listed path that passes (stale)
  - Both reports list the entries under each failing file, `❓unclassified` when none does (those files first); `run_live.ts` also warns on an unclassified one
- All current entries are embedding-layer decisions that outlive the Prettier delegation;
  if an entry about the Prettier-fallback boundary itself is ever added, group it under a separate heading in DIVERGENCES.md so the removal scope stays obvious when the fallback goes away

### Embedded language formatting

Embedded languages (e.g. css-in-js, CSS front matter YAML) go through the `FormatDispatcher` (defined in `oxc_formatter_core`) assembled by `src/core/embed/dispatcher.rs`.

Routing is ONE table (`route_embedded` in `src/core/language.rs`, which also maps the LSP `languageId`):

- `Native` languages (js/ts/css/graphql/yaml/json/markdown/toml/html/vue/angular/...) get a Rust branch
- `Prettier` set (svelte/astro/handlebars/mdx) goes to the Prettier Doc→IR channel (`embed/prettier_doc.rs`)
- everything else is deliberately preserved

Language-pair data crosses as `DispatchRequest::parent_context` markers the dispatcher translates for the child, so no language crate depends on another.

Vocabulary: "fallback" = the dispatcher's optional `PrettierDocFallback` slot (a build/root may not install one).
The pure Rust build runs fallback-less, so non-native embeds (e.g. a ` ```svelte ` code block, custom front matter) deliberately stay verbatim.

The roots install `SessionServices`, all via `embed/services.rs::for_root` (one definition per build; the napi one takes the `ExternalServices` transport, and adds the Prettier fallback / string embedder / Tailwind sorter to the registry dispatcher): the JS/TS, CSS, Markdown and HTML file roots (`core/format.rs`, `PhysicalFile` sessions, both builds) and the Svelte/Astro `<script>` and Astro frontmatter root (`api/text_to_doc_api.rs`, `VirtualDocument` session, napi only).

Which languages may dispatch AT ALL from a given host is the host crate's own gate (e.g. `oxc_formatter_css` dispatches only `yaml`/`toml` front matter, `oxc_formatter_markdown` every fenced code block's language); the shared `route_embedded()` table then decides who serves the language.
Adding a dispatch call to a host crate is therefore a routing decision (check `route_embedded()` and the xxx-in-yyy fixtures of `conformance/fixtures/` when doing so. A root needing a bespoke service set would assemble the `SessionServices` struct literally), none does today.
`embeddedLanguageFormatting: off` installs the dispatcher with `SessionServices::embedded_languages_off` (see `FormatSession::formats_embedded_languages`), and no Prettier fallback or string embedder; every builder consults the same off-gate, `ResolvedDispatchConfig::is_embedded_formatting_enabled`.
Tracing span namespaces: `oxfmt::embed::` = pure Rust work, `oxfmt::external::` = napi-crossing calls.

Per-language options are NOT built up front: `ResolvedDispatchConfig` maps them lazily at dispatch time (`OnceLock`-memoized) from the host file's resolved config, including the Prettier options JSON for the JS-side consumers. `src/core/external_services.rs` bridges the napi callbacks into these factories.

A separate string-out channel (the session's `string_embedder` service, NOT the dispatcher) carries JSDoc's string-in/string-out consumer:

- JSDoc fenced code blocks: the host (`oxc_formatter`) embeds only the `prettier-plugin-jsdoc` set (css/less/scss/json/yaml/html), then routing follows ONE rule, the same `route_embedded` table
  - a `Native` fence language (the whole set) formats through `FormatSession::dispatch_to_string` via a thin string adapter (`embed/jsdoc_fence.rs`, EVERY build, wired by `services::for_root`)
  - everything else stays verbatim
  - the embedder carries the caller's effective print width (a `PrintWidth` override), so a fence prints at the same width a JS/TS snippet in the same position would (see `upstream-jsdoc-bugs.md` #11 for the deliberate divergence from upstream's flat `printWidth - 4`)

NOTE: The string-out channel outlives the html rewrite; its exit criterion is owned by `oxc_formatter_core`'s AGENTS.md (domain (4)).
The half owned here: JSDoc's string-out is NOT structural, fences can move to IR-out (session dispatch inside the comment IR).
The printer already has the per-line prefix mechanism the `*` continuation needs (`prefix_align`); what remains is JSDoc emitting its output as lines plus embedded IR instead of one string, deferred for verification time, not by design.

### Tailwind CSS class sorting

Tailwind class sorting (`sortTailwindcss`) splits responsibilities:

- Rust collects classes into `FormatElement::TailwindClass`
  - `className` etc. in JS/TS, `@apply` in CSS — incl. css-in-js and JSDoc fenced blocks
  - `class` and the listed attributes in HTML / Vue / Angular, and as JS their bindings (Vue's `:a`, Angular's `[a]` and `[ngClass]`), read per dialect as prettier-plugin-tailwindcss reads `tailwindAttributes` (`oxc_formatter_htmlish`'s `TailwindAttributes`)
- and the JS side sorts them in one batch
  - `sortTailwindClasses` → tailwind's `getClassOrder`, which needs the resolved Tailwind config

Embedded children add classes into the `FormatSession`'s class scope, shared with the parent, so the root document sorts them in the same batch.

The four data paths (JS/TS top-level / other standalone roots / embedded parts / JSDoc fenced blocks) are documented at `embed::services::for_root` (napi definition).
No CSS goes to Prettier for this; the pure Rust build never collects at all (the JS, CSS and HTML mappers gate collection behind napi, since no sorter exists there).
The languages Prettier formats (Svelte, Astro, ...) sort with `prettier-plugin-tailwindcss` instead.

## Known issues

- IR handed to Prettier as a doc (`prettier_compat/to_prettier_doc.rs`, a part a Prettier host embeds) drops `host_frame` / `host_part`:
  Prettier's doc has no root of an earlier point, so a host's `${}` spliced inside a child's root reads the child's root there,
  and its template literal's value changes as in Prettier's own output (DIVERGENCES.md#host-part-in-child-root)

## Verification

```sh
cargo c
cargo c --no-default-features
cargo c --features detect_code_removal
```

Also run `clippy` for the same configurations and resolve all warnings.

Run tests with:

```sh
# Run unit test in Rust
cargo t
# Run E2E test
pnpm build-dev && pnpm t
# Update snapshots
pnpm t -u

# Run conformance tests (`conformance:fixture`, `conformance:prettier` and `conformance:live`)
pnpm build-dev && pnpm download-externals && pnpm conformance
# Print the diffs of Prettier's test suite matching a path substring, without writing the report
pnpm conformance:prettier --filter <substring>
```

To manually verify the CLI behavior after building:

```sh
pnpm build-test

# Show help
node ./dist/cli.js --help
# Stdin (Prettier's `--config=<cfg> <file>` equivalent)
cat <file> | node ./dist/cli.js --config=<cfg> --stdin-filepath=<file>
# With log
OXC_LOG=debug node ./dist/cli.js --threads=1 <file>
```

NOTE: `pnpm build-dev` combines `pnpm build-js` and `pnpm build-napi`, so you don't need to run them separately.

To compare formatting output with Prettier:

```sh
# Use a shared config file (e.g., fmt.json) because Oxfmt and Prettier have different default printWidth.
# Example fmt.json: { "printWidth": 80 }
cat <file> | node ./dist/cli.js --config=fmt.json --stdin-filepath=<file>
node ./node_modules/prettier/bin/prettier.cjs --config=fmt.json <file>
```

## Test organization (`test/` directory)

### `test/api/`: Node.js API tests

Focuses on what a fixture cannot show: the API surface, error behavior (code kept as-is, label offsets), file-name routing, and comparisons between outputs. No fixtures, test inputs are inline in each test file.
Formatting results go to `conformance/fixtures/` instead, or the owning crate's `tests/fixtures/` for single-language behavior (see "Divergence vs Prettier").

- Multiple `*.test.ts` files coexist in a flat directory (no subdirectories)

### `test/cli/`: CLI fixture-driven tests

A single `cli.test.ts` auto-discovers and runs all fixture directories via `utils.ts`.

- Each fixture directory contains:
  - `options.json` — array of test cases (args, cwd, env, stdin, etc.)
  - `fixtures/` — input files for the test cases
  - `*.snap.md` — file snapshots (one per test case, named `0.snap.md`, `1.snap.md`, …)
- Adding a new CLI test: create a new directory with `options.json` and `fixtures/`, then run the test to generate snapshots
  - `fixtures/` represents a single project structure
  - Multiple test cases (different args, cwd, etc.) against the same structure go in one `options.json`
  - If a scenario needs a different project layout, create a separate directory
  - Name related directories with a shared prefix (e.g., `nested_config/`, `nested_config_no_root/`)
- If exceptional test cases are required, place a separate `*.test.ts` file for them

### `test/lsp/`: LSP integration tests

Each test directory follows the 1:1:1 rule:

- 1 test file (`*.test.ts` with the same name as the directory)
- 0 or 1 `fixtures/` directory
- Snapshots are colocated in `__snapshots__/` by Vitest

Shared helpers are in `utils.ts` at the `test/lsp/` level.

## After updating `Oxfmtrc` (`src/core/oxfmtrc.rs`)

When modifying the `Oxfmtrc` struct (and configuration options):

- Run `just formatter-schema-json` to update `npm/oxfmt/configuration_schema.json`
- Run `just formatter-config-ts` to regenerate `src-js/config.generated.ts` from the schema
- Run `cargo test -p website_formatter` to update schema markdown snapshots
  - Then, `cargo insta accept`
