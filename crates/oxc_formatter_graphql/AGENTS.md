# Coding agent guides for `crates/oxc_formatter_graphql`

Follow @../oxc_formatter_core/FORMATTER_POLICY.md , this file holds only the GraphQL-specific rules and translations.
Known divergences live in DIVERGENCES.md.

## Overview

Prettier compatible GraphQL formatter (`oxfmt`'s Tier 1 backend), using the `oxc_formatter_core` APIs.

### Parser

Parses with [`oxc-graphql-parser`](https://crates.io/crates/oxc-graphql-parser), pinned via the workspace `Cargo.toml`.
Parse behavior and why it is a fork are that repo's `AGENTS.md`.

### Error semantics

The shared policy applies; GraphQL specifics:

- `oxc-graphql-parser` is error-tolerant (returns an AST even for invalid input), but any parse error still bails out
  - Several printer shortcuts (e.g. `close_delim_start`) are sound only under this guarantee

### Comments

`graphql-js` does not attach comments to the AST;
Prettier collects them from the token stream and attaches leading/trailing/dangling per node.

This crate instead collects comment spans into a positional cursor, drained in source order by claim points spread through the printers, like the other `oxc_formatter_*` crates.

- Units (the policy's unit rule): a type (`[String!]!`), whose comments `write_type` prints after the whole type
- The policy's opener rule needs no code: nothing claims a comment right after `{` / `(` / `[`, so `write_sequence`'s leading flush takes it
  - Prettier's attachment differs for some openers, see DIVERGENCES.md
- Two constraints the code cannot show:
  - the cursor is monotonic: every claim point must drain everything inside the span it just printed, or a later flush point's gap range inverts and panics (issue #24927)
  - trailing claims are bounded at the literal's SOURCE position, or re-formatting is not idempotent (`g: # c` must not become `g # c` + `:`)

### Strings

Prettier prints `StringValue` from `graphql-js`'s _cooked_ value and re-encodes it.
`oxc-graphql-parser`'s `StringValue.value` is that for a regular string,
but a block string's only has its line endings normalized, so `src/print/string.rs` adds:

- the GraphQL spec `BlockStringValue` algorithm (dedent + blank-line trimming)
- Prettier's re-encoding (`"`/`\` escaped, newline as `\n`, `"""` as `\"""`)

Dedenting in the parser would copy every indented block string into the arena: the formatter borrows its lines instead (measured +7.7% instructions on a description-heavy schema).

Blank-line runs inside block strings are part of the string VALUE and are emitted with `exact_line_breaks()`. Values are written pre-trimmed, the core printer never trims.

## Verification

Manual checks:

```sh
cargo run -p oxc_formatter_graphql --example graphql_formatter [filename]
```

A good large real-world stress input is GitHub's public GraphQL schema (~72k lines).
It is too large and third-party to commit as a fixture, bug-catching shapes are distilled into `tests/fixtures/graphql/implements-width.graphql`:

```sh
curl -sL https://docs.github.com/public/fpt/schema.docs.graphql -o /tmp/github-schema.graphql
diff <(node apps/oxfmt/node_modules/prettier/bin/prettier.cjs --parser=graphql /tmp/github-schema.graphql) \
  <(cargo run -q -p oxc_formatter_graphql --example graphql_formatter /tmp/github-schema.graphql)
```
