// A `Promise` default export that resolves to the config object is supported.
import { defineConfig } from "#oxlint";

export default Promise.resolve(
  defineConfig({
    rules: {
      "no-debugger": "error",
    },
  }),
);
