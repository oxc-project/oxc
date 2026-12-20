import assert from "node:assert";

import type { Plugin } from "#oxlint/plugins";

const plugin: Plugin = {
  meta: {
    name: "bom-plugin",
  },
  rules: {
    bom: {
      create(context) {
        // Check file has not been formatted by accident.
        // We want the fixture files not to have trailing whitespace to check diagnostics at very end of file.
        const sourceText = context.sourceCode.text;
        assert(sourceText.endsWith(";"), "Fixture file has been formatted");

        return {
          Program(node) {
            const comments = context.sourceCode.getAllComments().map((comment) => ({
              start: comment.start,
              end: comment.end,
              text: sourceText.slice(comment.start, comment.end),
            }));
            context.report({
              message:
                "\n"
                + `hasBOM: ${context.sourceCode.hasBOM}\n`
                + `sourceText: ${JSON.stringify(sourceText)}\n`
                + `Program span: ${node.start}-${node.end}`
                + (comments.length === 0 ? "" : `\ncomments: ${JSON.stringify(comments)}`),
              node,
            });
          },
          DebuggerStatement(node) {
            context.report({
              message: `Debugger statement at ${node.start}-${node.end}`,
              node,
            });
          },
          Identifier(node) {
            context.report({
              message: `Identifier ${JSON.stringify(node.name)} at ${node.start}-${node.end}`,
              node,
            });
          },
          Literal(node) {
            if (typeof node.value !== "string") return;
            context.report({
              message: `String literal ${JSON.stringify(node.value)} at ${node.start}-${node.end}`,
              node,
            });
          },
        };
      },
    },
  },
};

export default plugin;
