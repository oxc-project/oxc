# Content mappers

Oxc has no code for any of the languages here. Their packages generate TypeScript or JavaScript with mappings, and Oxc does the rest.

```sh
pnpm --filter oxc-transform run build-test # from the repository root
cd napi/transform/examples/content-mapper
npm install --no-package-lock
npm start
npm run start:runtime
```

## Declarations: `npm start`

Generates `.d.ts` files without a type checker, from the content mappers that each language maintains.

`mapper.mjs` starts a mapper and speaks the content mapper protocol. `run.mjs` passes its result to `mappedIsolatedDeclarationSync`.

`Counter.vue` is expected to fail with TS9037: `@vue/content-mapper` does not write an explicit type for the component.

## Runtime JavaScript: `npm run start:runtime`

Compiles `Clicker.vue` and `Clicker.svelte` with `mappedTransformSync`, runs them in a DOM, clicks their button, and checks their source map and style.

This is a prototype of an output that content mappers do not have today. What they return for type checking cannot run: it leaves out templates. `runtime/vue.mjs` and `runtime/svelte.mjs` stand in for the mapper packages. They call each framework's own compiler and return its result in the content mapper format, with styles as supplemental files.
