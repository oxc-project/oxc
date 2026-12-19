# Oxc Minify

See [usage instructions](https://oxc.rs/docs/guide/usage/minifier).

If you encounter incorrect output, [submit a bug report](https://github.com/oxc-project/oxc/issues/new?assignees=&labels=C-bug&projects=&template=bug_report.md).

### Performance and Compression Size

See [minification-benchmarks](https://github.com/privatenumber/minification-benchmarks) for details.

The minifier implements constant folding, variable inlining, dead code elimination,
and name mangling. See the benchmarks for current speed and compression comparisons.

## Caveats

Transform TypeScript, TSX, and JSX to JavaScript before minification. `oxc-minify` does not
run those transforms for you.

To maximize performance, `oxc-minify` assumes the input code is semantically correct.
It uses `oxc-parser`'s fast mode to parse the input code,
which does not check for semantic errors related to symbols and scopes.

## API

### Functions

```typescript
// Synchronous minification
minifySync(
  filename: string,
  sourceText: string,
  options?: MinifyOptions,
): MinifyResult

// Asynchronous minification
minify(
  filename: string,
  sourceText: string,
  options?: MinifyOptions,
): Promise<MinifyResult>
```

Use `minifySync` for synchronous minification. Use `minify` for asynchronous minification, which can be beneficial in I/O-bound or concurrent scenarios, though it adds async overhead.

### Example

```javascript
import { minifySync } from "oxc-minify";

const filename = "test.js";
const code = "const x = 'a' + 'b'; console.log(x);";
const options = {
  compress: {
    target: "esnext",
  },
  mangle: {
    toplevel: false,
  },
  codegen: {
    removeWhitespace: true,
  },
  sourcemap: true,
};
const result = minifySync(filename, code, options);
// Or use async version: const result = await minify(filename, code, options);

console.log(result.code);
console.log(result.map);
```

### Preserving comments

Comments are removed by default. Use `codegen.comments.annotation` to keep annotations such as
`@__PURE__` and `@__NO_SIDE_EFFECTS__` for downstream bundlers:

```javascript
const result = minifySync("library.mjs", source, {
  codegen: {
    comments: { annotation: true },
  },
});
```

Set `codegen.comments.jsdoc` to preserve JSDoc comments, or `codegen.comments: true` to enable
both kinds. Regular comments are always removed. Legal comments are controlled separately by
`codegen.legalComments`. These options preserve comments on surviving code; compression can
still remove annotated code.

Preserved JSDoc comments aren't rewritten by mangling, so they can still refer to parameter,
variable or property names that have been renamed.

### Keeping functions out of line

Compression copies small functions to their callers and moves functions with a single caller to
the call. Add `/** @noinline */` to a function declaration to keep it as a function of its own, for
example because it should show up in profiles or stack traces:

```javascript
/** @noinline */
function forceLayout(document) {
  return document.body.clientHeight;
}
```

### Property-name mangling

Property mangling is opt-in and independent from identifier mangling. `include` is a JavaScript
`RegExp` and is required when `mangleProps` is present. Its source and flags are compiled with
[Rust's regex engine](https://docs.rs/regex/latest/regex/#syntax). Flags `i`, `m`, `s`, and `u` are
supported. Other JavaScript flags and unsupported syntax are reported in `errors`.

```javascript
const result = minifySync("component.js", source, {
  mangle: false,
  mangleProps: {
    include: /^_/,
    exclude: /^__public/,
    reserved: ["_externalApi"],
    quoted: false,
    cache: previousResult?.mangleCache,
  },
});

saveCache(result.mangleCache);
```

The returned `mangleCache` contains the input cache plus newly assigned names when parsing
finishes without errors, sorted by original name. A `false` cache value keeps that property
unchanged. Feeding the cache back keeps recorded mappings stable for later unminified input, but
the cache does not discover unchanged names that exist only in another input. Callers coordinating
separate files must pin or reserve those names explicitly. Property mappings are
single-application: do not minify already-mangled output with the same cache. Custom target names
may be shared deliberately, but must be valid JavaScript `IdentifierName` values and cannot be
`__proto__`, `constructor`, or `prototype`. The original name `__proto__` is always reserved and
cannot be used as a cache key.

With `quoted: false`, quoting is handled per occurrence: `obj._field` is eligible while
`obj["_field"]` is not. Property mangling assumes matching properties are never accessed through
arbitrary dynamic strings. Use `/* @__KEY__ */ "_field"` for a string that semantically names a
property, such as a reflective API argument. Names reached through direct `eval`, the `Function`
constructor, or `with` must be reserved or excluded explicitly.

Properties owned by unminified code, imported module namespaces, globals, DOM objects, or other
host APIs must also be excluded or reserved.

## Assumptions

`oxc-minify` makes some assumptions about the source code.

See https://github.com/oxc-project/oxc/blob/main/crates/oxc_minifier/docs/ASSUMPTIONS.md for details.

### Supports WASM

See https://stackblitz.com/edit/oxc-minify for usage example.
