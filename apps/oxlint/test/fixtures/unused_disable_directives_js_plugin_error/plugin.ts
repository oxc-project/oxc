import type { Plugin } from "#oxlint/plugins";

const plugin: Plugin = {
  meta: {
    name: "error-plugin",
  },
  rules: {
    error: {
      create() {
        throw new Error("Whoops!");
      },
    },
    "no-foo": {
      create(context) {
        return {
          Identifier(node) {
            if (node.name === "foo") {
              context.report({ message: "Unexpected foo", node });
            }
          },
        };
      },
    },
  },
};

export default plugin;
