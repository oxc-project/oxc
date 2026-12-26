import { defineConfig } from "#oxlint";

// Not `.oxlintrc.json`, because JS configs load after JSON configs.
// This plugin must load after the one that fails.
export default defineConfig({
  jsPlugins: ["./plugin.ts"],
});
