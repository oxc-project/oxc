import { defineConfig } from "#oxlint";

export default defineConfig({
  // @ts-expect-error - a `Promise` is not supported in `extends`
  extends: [Promise.resolve({ rules: { "no-debugger": "error" } })],
});
