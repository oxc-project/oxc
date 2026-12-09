import type { Plugin, Rule } from "#oxlint/plugins";

const rule: Rule = {
  meta: {
    fixable: "code",
  },
  create(context) {
    return {
      DebuggerStatement(node) {
        context.report({
          message: "Remove debugger statement",
          node,
          fix(fixer) {
            return fixer.remove(node);
          },
        });
      },
    };
  },
};

const plugin: Plugin = {
  meta: {
    name: "fix-unused-disable-directives-plugin",
  },
  rules: {
    "no-debugger": rule,
  },
};

export default plugin;
