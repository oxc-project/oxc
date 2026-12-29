# `@vue/content-mapper` as a pure transform

Status: not proposed upstream yet.

[`vue-content-mapper.patch`](vue-content-mapper.patch) applies to the published `@vue/content-mapper@4.0.0-alpha.20` package (`patch -p1` in its directory). The upstream change belongs in the TypeScript sources of [vuejs/language-tools](https://github.com/vuejs/language-tools), `packages/content-mapper`.

## Problem

Code generation is already pure, but the public entry points are not. `createContentMapper` needs `openProject` first, and it reads:

- `node_modules/vue/package.json`, for the Vue version
- the nearest `package.json` of each component, for the name that identifies it in its types
- the project's TypeScript package, for the syntax tree API and the parser
- the files of `plugins`

## Change

The patch only adds `@vue/content-mapper/pure.js`. Existing files are unchanged.

```js
import { createPureTransform } from "@vue/content-mapper/pure.js";

const transform = createPureTransform({ typescript, options: { target: 3.5 } });
const result = transform(fileName, content, identity);
```

The caller passes what the mapper used to look up: `target`, `identity` and `typescript`. `plugins` and `target: "auto"` throw, because they need the file system.

## Verified

For 100 generated components using props, events, `v-if`, `v-for`, scoped styles and CSS modules, results were equal to those of the unpatched mapper (text, mappings and directives), and the transform made no synchronous `node:fs` calls. The generator is `examples/vue-content-mapper/bench/fixture.mjs` in oxc-project/tsrs (`prototype/vue-content-mapper`).

## Open questions for upstream

- **Parser:** `typescript` was the mapper's own `loadTypeScript`, which parses in a separate `tsrs --api` process. A standalone transform needs a parser in the same process that gives the same syntax tree API.
- **Failures:** the existing mapper turns a failed code generation into an error in the file. The pure transform throws.
- **Types path:** without the `typesRoot` option, the output refers to the directory where the package is installed.
- **Declarations:** `.d.ts` files without a type checker need explicit types in the output. See the [README](../README.md#declarations).
