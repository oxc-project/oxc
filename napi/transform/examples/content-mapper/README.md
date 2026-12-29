# Declarations for Svelte, Astro and CSS Modules

Generates `.d.ts` files without a type checker, from the content mappers that each language maintains. Oxc has no code for any of these languages.

```sh
pnpm --filter oxc-transform run build-test # from the repository root
cd napi/transform/examples/content-mapper
npm install --no-package-lock
npm start
```

`mapper.mjs` starts a mapper and speaks the content mapper protocol. `run.mjs` passes its result to `mappedIsolatedDeclarationSync`.

`Counter.vue` is expected to fail with TS9037: `@vue/content-mapper` does not write an explicit type for the component.
