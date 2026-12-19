import type { Plugin } from "#oxlint/plugins";

const plugin: Plugin = {
  meta: { name: "@typescript-eslint/eslint-plugin" },
  rules: {
    "naming-convention": {
      create() {
        return {};
      },
    },
  },
};

export default plugin;
