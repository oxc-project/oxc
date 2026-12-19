import type { Plugin } from "#oxlint/plugins";

const plugin: Plugin = {
  meta: {
    name: "options-schema-invalid-plugin",
  },
  rules: {
    options: {
      meta: {
        // AJV fails to compile this schema, because the format doesn't exist
        schema: [{ type: "string", format: "not-a-format" }],
      },
      create(_context) {
        return {};
      },
    },
  },
};

export default plugin;
