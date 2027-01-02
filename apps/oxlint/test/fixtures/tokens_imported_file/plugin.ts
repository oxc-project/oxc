/**
 * Test that tokens and comments are available in a linted file which is also imported by another linted file.
 * `dependency.js` is outside `files`, so it's only parsed as an import, and the plugin never sees it.
 */
import type { Plugin, Rule } from "#oxlint/plugins";

const rule: Rule = {
  create(context) {
    const { sourceCode } = context;

    context.report({
      message: sourceCode.tokensAndComments
        .map(({ type, value }) => `${type} ${JSON.stringify(value)}`)
        .join("\n"),
      node: sourceCode.ast,
    });

    return {};
  },
};

const plugin: Plugin = {
  meta: { name: "tokens-plugin" },
  rules: { tokens: rule },
};

export default plugin;
