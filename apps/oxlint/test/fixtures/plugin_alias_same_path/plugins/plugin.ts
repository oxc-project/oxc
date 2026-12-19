import type { Plugin } from "#oxlint/plugins";

// Same plugin file registered under two aliases in `.oxlintrc.json`.
// Each alias must run its rules independently, with its own severity and options.
const plugin: Plugin = {
  rules: {
    marker: {
      meta: { schema: [{ type: "string" }] },
      create(context) {
        return {
          Program(node) {
            context.report({ node, message: String(context.options[0]) });
          },
        };
      },
    },
  },
};

export default plugin;
