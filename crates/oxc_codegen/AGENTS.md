# AGENTS.md

Output changes must also be made in the JS printer (`packages/codegen/src-js`). CI's `Test Codegen` job compares the two:

```sh
pnpm --filter oxc-codegen build-test
pnpm --filter oxc-codegen test
```
