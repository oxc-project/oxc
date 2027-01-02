import { describe, expect, it } from "vitest";
import { eslintCompatPlugin } from "../src-js/package/compat.ts";

import type { Context } from "../src-js/plugins/context.ts";
import type { SourceCode } from "../src-js/plugins/source_code.ts";
import type { Visitor } from "../src-js/plugins/types.ts";
import type { Rule } from "../src-js/plugins.ts";
import type { Program } from "../src-js/generated/types.d.ts";

// Dummy `Program` node
const PROGRAM: Program = { type: "Program" } as Program;

// File-level properties which the host linter provides on the rule context.
// Shared between the plain-object and ESLint-style layouts below.
interface FileProperties {
  cwd: string;
  filename: string;
  physicalFilename: string;
  sourceCode: SourceCode;
  languageOptions: Record<string, unknown>;
  settings: Record<string, unknown>;
}

interface RuleProperties {
  id: string;
  options: unknown[];
  report: () => void;
}

/**
 * Create a host rule context in the layout used by Rslint and other host linters:
 * a plain object with all properties as own properties.
 */
function createPlainObjectContext(fileProperties: FileProperties, ruleProperties: RuleProperties) {
  return { ...ruleProperties, ...fileProperties } as unknown as Context;
}

/**
 * Create a host rule context in ESLint's layout: own `id`, `options` and `report` properties,
 * with all other properties on another object which is its prototype.
 */
function createEslintStyleContext(fileProperties: FileProperties, ruleProperties: RuleProperties) {
  const fileContext = Object.freeze({ ...fileProperties });
  return Object.assign(Object.create(fileContext), ruleProperties) as unknown as Context;
}

/**
 * Convert a rule with `eslintCompatPlugin` and return the `create` method added to it.
 */
function getCreateMethod(rule: Rule): (context: Context) => Visitor {
  const plugin = eslintCompatPlugin({ meta: { name: "test" }, rules: { rule } });
  return (plugin.rules.rule as { create: (context: Context) => Visitor }).create;
}

const RULE_PROPERTIES: RuleProperties = {
  id: "test/rule",
  options: [{ opt: 1 }],
  report() {},
};

describe("eslintCompatPlugin host context layouts", () => {
  it("resolves file-level properties from a plain object context (Rslint layout)", () => {
    let seen: Record<string, unknown> | undefined;
    const rule: Rule = {
      meta: { type: "problem", schema: [] },
      createOnce(context) {
        return {
          Program() {
            const { filename, physicalFilename, cwd, sourceCode, settings, languageOptions } =
              context;
            seen = { filename, physicalFilename, cwd, sourceCode, settings, languageOptions };
          },
        };
      },
    };
    const create = getCreateMethod(rule);

    const sourceCode = {} as SourceCode,
      languageOptions = { ecmaVersion: 2026 },
      settings = { shared: 1 };
    const context = createPlainObjectContext(
      {
        cwd: "/cwd",
        filename: "/cwd/file.js",
        physicalFilename: "/cwd/file.js",
        sourceCode,
        languageOptions,
        settings,
      },
      RULE_PROPERTIES,
    );

    const { Program } = create(context);
    Program!(PROGRAM);

    expect(seen).toEqual({
      filename: "/cwd/file.js",
      physicalFilename: "/cwd/file.js",
      cwd: "/cwd",
      sourceCode,
      settings,
      languageOptions,
    });
  });

  it("resolves file-level properties from an ESLint-style context", () => {
    let seen: Record<string, unknown> | undefined;
    const rule: Rule = {
      meta: { type: "problem", schema: [] },
      createOnce(context) {
        return {
          Program() {
            const { filename, physicalFilename, cwd, sourceCode, settings, languageOptions } =
              context;
            seen = { filename, physicalFilename, cwd, sourceCode, settings, languageOptions };
          },
        };
      },
    };
    const create = getCreateMethod(rule);

    const sourceCode = {} as SourceCode,
      languageOptions = { ecmaVersion: 2026 },
      settings = { shared: 1 };
    const context = createEslintStyleContext(
      {
        cwd: "/cwd",
        filename: "/cwd/file.js",
        physicalFilename: "/cwd/file.js",
        sourceCode,
        languageOptions,
        settings,
      },
      RULE_PROPERTIES,
    );

    const { Program } = create(context);
    Program!(PROGRAM);

    expect(seen).toEqual({
      filename: "/cwd/file.js",
      physicalFilename: "/cwd/file.js",
      cwd: "/cwd",
      sourceCode,
      settings,
      languageOptions,
    });
  });

  it("copies `id`, `options` and `report` from the host context", () => {
    let seen: Record<string, unknown> | undefined;
    const rule: Rule = {
      meta: { type: "problem", schema: [] },
      createOnce(context) {
        return {
          Program() {
            seen = { id: context.id, options: context.options, report: context.report };
          },
        };
      },
    };
    const create = getCreateMethod(rule);

    const context = createPlainObjectContext(
      {
        cwd: "/cwd",
        filename: "/cwd/file.js",
        physicalFilename: "/cwd/file.js",
        sourceCode: {} as SourceCode,
        languageOptions: {},
        settings: {},
      },
      RULE_PROPERTIES,
    );

    const { Program } = create(context);
    Program!(PROGRAM);

    expect(seen).toEqual(RULE_PROPERTIES);
  });

  it("runs `after` hook with a plain object context", () => {
    let afterCount = 0;
    const rule: Rule = {
      meta: { type: "problem", schema: [] },
      createOnce() {
        return {
          after() {
            afterCount++;
          },
        };
      },
    };
    const create = getCreateMethod(rule);

    const sourceCode = { ast: PROGRAM } as unknown as SourceCode;
    const context = createPlainObjectContext(
      {
        cwd: "/cwd",
        filename: "/cwd/file.js",
        physicalFilename: "/cwd/file.js",
        sourceCode,
        languageOptions: {},
        settings: {},
      },
      RULE_PROPERTIES,
    );

    const visitor = create(context);
    expect(afterCount).toBe(0);

    // End of AST traversal triggers the `after` hook via the `onCodePathEnd` handler
    const { onCodePathEnd } = visitor as {
      onCodePathEnd?: (codePath: unknown, node: unknown) => void;
    };
    onCodePathEnd?.(null, PROGRAM);
    expect(afterCount).toBe(1);
  });

  it("runs pending `after` hooks from the previous file when `sourceCode` changes", () => {
    let afterCount = 0;
    const rule: Rule = {
      meta: { type: "problem", schema: [] },
      createOnce() {
        return {
          after() {
            afterCount++;
          },
        };
      },
    };
    const create = getCreateMethod(rule);

    const context1 = createPlainObjectContext(
      {
        cwd: "/cwd",
        filename: "/cwd/file.js",
        physicalFilename: "/cwd/file.js",
        sourceCode: { ast: PROGRAM } as unknown as SourceCode,
        languageOptions: {},
        settings: {},
      },
      RULE_PROPERTIES,
    );
    // First file's traversal is never completed (e.g. an error occurred during it)
    create(context1);
    expect(afterCount).toBe(0);

    // Starting a new file (different `sourceCode`) runs the pending `after` hook
    const context2 = createPlainObjectContext(
      {
        cwd: "/cwd",
        filename: "/cwd/file2.js",
        physicalFilename: "/cwd/file2.js",
        sourceCode: { ast: PROGRAM } as unknown as SourceCode,
        languageOptions: {},
        settings: {},
      },
      RULE_PROPERTIES,
    );
    create(context2);
    expect(afterCount).toBe(1);
  });
});
