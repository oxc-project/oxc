import { describe, expect, it } from "vitest";
import { eslintCompatPlugin } from "../src-js/package/compat.ts";

import type { Plugin } from "../src-js/plugins/load.ts";

describe("eslintCompatPlugin", () => {
  it("reads file context from own properties of context passed to `create`", () => {
    let seen: unknown[] = [];

    const plugin = eslintCompatPlugin({
      meta: { name: "test" },
      rules: {
        rule: {
          createOnce(context) {
            return {
              Program() {
                seen = [context.id, context.filename, context.sourceCode];
              },
            };
          },
        },
      },
    } as Plugin);

    const sourceCode = { ast: { type: "Program" } };
    const eslintContext = {
      id: "test/rule",
      options: [],
      settings: {},
      languageOptions: {},
      filename: "file.js",
      physicalFilename: "file.js",
      cwd: "/",
      sourceCode,
      report() {},
    };

    const rule = plugin.rules.rule as any;
    const visitor = rule.create(eslintContext);
    visitor.Program();

    expect(seen).toEqual(["test/rule", "file.js", sourceCode]);
  });
});
