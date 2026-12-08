import type { Plugin } from "#oxlint/plugins";

const plugin: Plugin = {
  meta: { name: "eslint-plugin-foo" },
  rules: {
    "no-var": {
      create(context) {
        return {
          VariableDeclaration(node) {
            if (node.kind === "var") context.report({ message: "Use `let` or `const`", node });
          },
        };
      },
    },
  },
};

export default plugin;
