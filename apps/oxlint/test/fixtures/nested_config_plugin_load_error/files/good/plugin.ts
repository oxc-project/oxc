import type { Plugin } from "#oxlint/plugins";

const plugin: Plugin = {
  meta: {
    name: "good-plugin",
  },
  rules: {
    no_debugger: {
      create(context) {
        return {
          DebuggerStatement(node) {
            context.report({ message: "Unexpected debugger statement", node });
          },
        };
      },
    },
  },
};

export default plugin;
