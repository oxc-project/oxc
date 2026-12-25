# AGENTS.md

## Adding or changing a lint rule

Run commands from the repository root.

- For a new rule, run `just new-rule <name> [plugin]` (default: `eslint`). For example, `just new-ts-rule <name>` selects `typescript`. Check the rule category and registration in `src/rules.rs`.
- For an existing rule, edit its module under `src/rules/` directly. Follow the visitor pattern used by nearby rules.
- Add inline `Tester` pass/fail cases and expected fixes where applicable. See [no_debugger.rs](src/rules/eslint/no_debugger.rs) and run its test with `cargo test -p oxc_linter --lib rules::eslint::no_debugger::test -- --exact`. Append new cases to the end of their list (`pass`, `fail` or `fix`) instead of inserting them between existing ones.
- The website formats the examples in rule docs with Oxfmt. Where that would change what an example shows (e.g. it adds or removes parentheses, or joins lines), wrap the code block in `<!-- prettier-ignore-start -->` and `<!-- prettier-ignore-end -->`. See [no_unsafe_negation.rs](src/rules/eslint/no_unsafe_negation.rs).
- For React Compiler lint rules, use [compiler fixtures](../oxc_react_compiler/AGENTS.md#tests) instead of inline `Tester` cases. Fix compiler diagnostics in [react/compiler](https://github.com/react/compiler), which `crates/oxc_react_compiler` mirrors. Rule options, file gating and their `apps/oxlint/test/fixtures/react_<topic>/` fixtures stay in oxc.

## Rule code generation

- After adding or modifying a rule, run `cargo lintgen` to regenerate the rule enum and runner implementations.
- When changing the generator in `tasks/linter_codegen/` or the generated rule runners in `crates/oxc_linter/src/generated/`, run `cargo lintgen` followed by `cargo lint-timings` to keep rule metadata and timings in sync.
