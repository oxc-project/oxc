import { defineConfig } from "#oxlint";

async function createConfig() {
  return defineConfig({
    rules: {
      "no-debugger": "error",
      eqeqeq: "warn",
    },
  });
}

export default createConfig();
