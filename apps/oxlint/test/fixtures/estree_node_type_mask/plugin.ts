import type { Plugin, Rule } from "#oxlint/plugins";

const createOnceDebuggerRule: Rule = {
  createOnce(context) {
    return {
      DebuggerStatement(node) {
        context.report({
          node,
          message: "createOnce matched DebuggerStatement",
        });
      },
    };
  },
};

const createTsJsxRule: Rule = {
  create(context) {
    return {
      TSAsExpression(node) {
        context.report({
          node,
          message: "create matched TSAsExpression",
        });
      },
      JSXOpeningElement(node) {
        context.report({
          node,
          message: "create matched JSXOpeningElement",
        });
      },
    };
  },
};

const plugin: Plugin = {
  meta: {
    name: "mask-plugin",
  },
  rules: {
    "create-once-debugger": createOnceDebuggerRule,
    "create-ts-jsx": createTsJsxRule,
  },
};

export default plugin;
