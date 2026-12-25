import type { Plugin, Rule } from "#oxlint/plugins";

const createRule = (type: "string" | "number"): Rule => ({
  meta: {
    schema: { $id: "duplicate.json", type: "array", items: { type } },
  },
  create(_context) {
    return {};
  },
});

// Neither rule is enabled, but IDs of schemas are checked when the plugin loads
const plugin: Plugin = {
  meta: {
    name: "options-schema-duplicate-id-plugin",
  },
  rules: {
    first: createRule("string"),
    second: createRule("number"),
  },
};

export default plugin;
