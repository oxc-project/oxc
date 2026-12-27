import assert from "node:assert";

import type { Plugin, Rule } from "#oxlint/plugins";

const rule: Rule = {
  create(context) {
    const { sourceCode } = context;
    const { problems, directives } = sourceCode.getDisableDirectives();

    assert.strictEqual(problems.length, 0, `Expected no problems, got ${problems.length}`);

    // Test that we have directives
    assert(directives.length > 0, "Expected some directives");

    // Test directive types
    const [
      blockDirectivesCount,
      lineDirectivesCount,
      nextLineDirectivesCount,
      enableDirectivesCount,
    ] = directives.reduce(
      ([blockDirectives, lineDirectives, nextLineDirectives, enableDirectives], { type }) => [
        blockDirectives + (type === "disable" ? 1 : 0),
        lineDirectives + (type === "disable-line" ? 1 : 0),
        nextLineDirectives + (type === "disable-next-line" ? 1 : 0),
        enableDirectives + (type === "enable" ? 1 : 0),
      ],
      [0, 0, 0, 0],
    );

    assert(blockDirectivesCount > 0, "Expected block directives");
    assert(lineDirectivesCount > 0, "Expected line directives");
    assert(nextLineDirectivesCount > 0, "Expected next-line directives");
    assert(enableDirectivesCount > 0, "Expected enable directives");

    assert.deepStrictEqual(
      directives.map(({ type, value, justification }) => [type, value, justification]),
      [
        ["disable", "no-unused-vars", ""],
        ["disable", "no-unused-vars", ""],
        ["disable-next-line", "no-console", ""],
        ["disable-next-line", "no-console", ""],
        ["disable-line", "no-unused-vars", ""],
        ["disable-line", "no-unused-vars", ""],
        ["disable", "no-foo", "justification for disabling no-foo"],
        ["disable", "no-bar", "justification for disabling no-bar"],
        ["disable", "no-unused-vars", ""],
        ["disable", "no-unused-vars", ""],
        ["enable", "no-unused-vars", ""],
        ["enable", "no-unused-vars", ""],
        ["disable", "", "rule-less oxlint block"],
        ["enable", "", "rule-less oxlint enable"],
        ["disable", "", "rule-less eslint block"],
        ["enable", "", "rule-less eslint enable"],
        ["disable-next-line", "", "rule-less oxlint next-line"],
        ["disable-next-line", "", "rule-less eslint next-line"],
        ["disable-line", "", "rule-less oxlint line"],
        ["disable-line", "", "rule-less eslint line"],
        ["disable-next-line", "no-debugger", "unspaced"],
        ["disable-next-line", "no-debugger", "single"],
        ["disable-line", "no-debugger", "spans lines"],
        ["disable", "@typescript-eslint/no-unused-vars, no-debugger", "reason -- details"],
        ["enable", "@typescript-eslint/no-unused-vars, no-debugger", "done"],
        ["disable-next-line", "", "all rules"],
        ["disable-next-line", "no-debugger no-console", "multiple"],
        ["disable-next-line", "no-debugger", ""],
        ["disable-next-line", "my-plugin/my-rule -not-a-separator", ""],
        ["disable-next-line", "no-debugger", "whitespace"],
      ],
    );

    for (const directive of directives) {
      assert(sourceCode.getAllComments().includes(directive.node));
    }

    context.report({
      message:
        `getDisableDirectives:\n`
        + `  total: ${directives.length}\n`
        + `  block: ${blockDirectivesCount}\n`
        + `  line: ${lineDirectivesCount}\n`
        + `  next-line: ${nextLineDirectivesCount}\n`
        + `  enable: ${enableDirectivesCount}`,
      node: sourceCode.ast.body[0],
    });

    return {};
  },
};

const plugin: Plugin = {
  meta: { name: "get-disable-directives-plugin" },
  rules: {
    "get-disable-directives": rule,
  },
};

export default plugin;
