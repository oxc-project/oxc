# Node.js bindings

Add binding regressions to the affected package's Vitest suite in `test/`. Rebuild the native binding after Rust changes so the tests exercise the updated code.

Run from the repository root, substituting the affected package name for `oxc-parser`:

```sh
pnpm --filter oxc-parser run build-test
pnpm --filter oxc-parser test
```

The same commands work for `oxc-minify`, `oxc-transform`, `oxc-transform-react` and `oxc-transform-relay`. Without a filter, the root `pnpm run build-test` and `pnpm test` scripts also target apps and packages outside `napi/`.

For parser browser tests, the native build alone is insufficient. Follow the [WASI browser setup](../.github/workflows/ci.yml) for Chromium, the WASI builds and `npm-dir` before running `pnpm --filter oxc-parser run test-browser --run`.

`oxc-playground` has no Vitest suite and its `build-test` script skips the build. Check the affected stage in [lib.rs](playground/src/lib.rs) and its [options](playground/src/options.rs).
