# AGENTS.md

Extend the existing Rust integration cases in `tests/integration/` (`js.rs`, `ts.rs`, `sourcemap.rs` or `comments.rs` as appropriate). Run `cargo test -p oxc_codegen` from the repository root.

Output changes must also be made in the JS printer (`packages/codegen/src-js`). To compare both printers against [local fixtures](../../packages/codegen/test/fixtures/README.md) and [external suites](../../tasks/coverage/README.md) (Test262, TypeScript and ESTree), run:

```sh
pnpm --filter oxc-codegen build-test
pnpm --filter oxc-codegen test
```
