import { defineConfig } from "#oxlint";

const base = Promise.resolve(
  defineConfig({
    rules: {
      "no-debugger": "error",
    },
  }),
);

export default defineConfig({
  // @ts-expect-error - we are testing invalid config
  extends: [base],
});
