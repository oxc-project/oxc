import type { Plugin } from "#oxlint/plugins";

const plugin: Plugin = {
  meta: {
    name: "options-schema-unused-rules-plugin",
  },
  rules: {
    // Not enabled in config, so it doesn't matter that its schema can't be compiled
    "unused-invalid-schema": {
      meta: {
        schema: [{ type: "string", format: "not-a-format" }],
      },
      create(_context) {
        return {};
      },
    },

    // Rule is enabled, and its schema refers to the schema of a rule which isn't
    "ref-to-unused": {
      meta: {
        schema: [{ $ref: "unused-with-id.json#/definitions/shared" }],
      },
      create(context) {
        return {
          DebuggerStatement(node) {
            context.report({ message: `options: ${JSON.stringify(context.options)}`, node });
          },
        };
      },
    },

    "unused-with-id": {
      meta: {
        schema: {
          $id: "unused-with-id.json",
          type: "array",
          definitions: {
            shared: {
              type: "object",
              properties: { fromSchema: { type: "number", default: 10 } },
              additionalProperties: false,
            },
          },
        },
      },
      create(_context) {
        return {};
      },
    },
  },
};

export default plugin;
