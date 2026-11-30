# Architecture

Oxc is a collection of JavaScript and TypeScript tools written in Rust. The compiler crates can be used independently or composed into a larger toolchain.

## Repository layout

- `crates/` contains the compiler, linter, formatter, and shared infrastructure crates. The [`oxc` crate](./crates/oxc) re-exports compiler crates through Cargo features.
- `apps/` contains the Oxlint and Oxfmt CLIs and their JavaScript integrations.
- `napi/` contains Node.js bindings for the compiler crates and the playground.
- `npm/` contains npm packages for the CLIs, AST types, runtime helpers, and lint plugins. `packages/` contains JavaScript packages such as [`oxc-codegen`](./packages/codegen).
- `tasks/` contains generators, benchmarks, and conformance runners.

## Compiler pipeline

1. `oxc_parser` is a hand-written recursive descent parser that produces an AST, comments, and diagnostics.
2. `oxc_semantic` builds scopes, bindings, and identifier references. Tools can use this information to resolve names and track references across scopes.
3. `oxc_transformer` lowers TypeScript, JSX, and modern JavaScript syntax for the target environment. `oxc_minifier` compresses the AST and uses `oxc_mangler` for name mangling.
4. `oxc_codegen` prints the AST as source code and can generate a source map.

The AST is allocated in an arena provided by `oxc_allocator`. The AST uses distinct types where ESTree uses a generic `Identifier`. A declaration introduces a `BindingIdentifier`, a use of that binding is an `IdentifierReference`, and a non-computed property name can be an `IdentifierName`. The AST tools generate the visitor and traversal code used by `oxc_ast_visit` and `oxc_traverse`. [AST tools](./tasks/ast_tools)

## Linting and formatting

- Oxlint discovers files and loads configuration in `apps/oxlint`. The `oxc_linter` crate runs rules using the AST and semantic information and produces diagnostics and fixes.
- Oxfmt discovers files and dispatches to formatters in `apps/oxfmt`. The `oxc_formatter` crate formats JavaScript and TypeScript. Other supported languages have dedicated formatter crates that share document and printing infrastructure through `oxc_formatter_core`. [Formatter policy](./crates/oxc_formatter_core/FORMATTER_POLICY.md)
- The language server shares workspace and document handling across both apps. Oxlint provides diagnostics and code actions, and Oxfmt provides document formatting. [Language server capabilities](./crates/oxc_language_server/README.md#server-capabilities)

For development commands and checks, see the [contributor guide](./CONTRIBUTING.md) and [repository guide](./AGENTS.md).
