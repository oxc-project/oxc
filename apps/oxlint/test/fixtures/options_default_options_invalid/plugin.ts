import type { Plugin } from "#oxlint/plugins";

const plugin: Plugin = {
  meta: {
    name: "options-default-options-invalid-plugin",
  },
  rules: {
    options: {
      meta: {
        // Rule is not enabled, but default options are checked when the plugin loads
        schema: [{ enum: ["always", "never"] }],
        defaultOptions: ["something_else"],
      },
      create(_context) {
        return {};
      },
    },
  },
};

export default plugin;
