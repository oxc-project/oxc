import { Worker } from "node:worker_threads";
import { afterEach, beforeEach, describe, expect, it, test, vi } from "vitest";

import { parse, parseSync } from "../src-js/index.js";
import { parse as parseRaw, parseSync as parseRawSync } from "./parser.ts";

import type { MockInstance } from "vitest";
import type {
  ExpressionStatement,
  ParserOptions,
  Program,
  TSTypeAliasDeclaration,
  VariableDeclaration,
} from "../src-js/index.js";

it.each([{}, { rawTransfer: true }, { experimentalLazy: true }])(
  "preserves structured diagnostic codes (%j)",
  (options) => {
    const result = parseRawSync("test.ts", "namespace N { export = value; }", options);
    const { scope, name } = result.errors[0].code!;
    expect({ scope, name }).toEqual({ scope: "TS", name: "1063" });
  },
);

describe("parse", () => {
  const code = "/* comment */ foo";

  it("uses the `lang` option", () => {
    const ret = parseSync("test.vue", code, { lang: "ts" });
    expect(ret.program.body.length).toBe(1);
    expect(ret.errors.length).toBe(0);
  });

  it("matches output", async () => {
    const ret = await parse("test.js", code);
    expect(ret.program.body.length).toBe(1);
    expect(ret.errors.length).toBe(0);
    expect(ret.comments.length).toBe(1);

    const comment = ret.comments[0];
    expect(comment).toEqual({
      type: "Block",
      start: 0,
      end: 13,
      value: " comment ",
    });
    expect(code.substring(comment.start, comment.end)).toBe("/*" + comment.value + "*/");
  });

  it("checks semantic", async () => {
    const code = "let x; let x;";
    let ret = await parse("test.js", code);
    expect(ret.errors.length).toBe(0);

    ret = await parse("test.js", code, {
      showSemanticErrors: true,
    });
    expect(ret.errors.length).toBe(1);
  });

  it("rejects module syntax in script without semantic checks", () => {
    const ret = parseSync("test.js", 'import "foo";\nexport {};', { sourceType: "script" });
    // Reported at `import` and `export` keywords
    expect(ret.errors.map((error) => error.labels[0].start)).toEqual([0, 14]);
  });

  describe("sets lang and sourceType", () => {
    const langs: ParserOptions["lang"][] = ["js", "ts", "jsx", "tsx"];

    test.each(langs)("%s", (lang) => {
      const code = "await(1)";
      const ret = parseSync("test.cjs", code, { lang, sourceType: "script" });
      expect(ret.errors.length).toBe(0);
      expect(ret.program.sourceType).toBe("script");
      // Parsed as `await(1)`
      expect((ret.program.body[0] as ExpressionStatement).expression.type).toBe("CallExpression");
    });

    test.each(langs)("%s", (lang) => {
      const code = "await(1)";
      const ret = parseSync("test.cjs", code, { lang, sourceType: "module" });
      expect(ret.errors.length).toBe(0);
      expect(ret.program.sourceType).toBe("module");
      // Parsed as `await 1`
      expect((ret.program.body[0] as ExpressionStatement).expression.type).toBe("AwaitExpression");
    });

    test.each(langs)("%s", (lang) => {
      const code = "return 123;";
      const ret = parseSync("test.cjs", code, { lang, sourceType: "commonjs" });
      expect(ret.errors.length).toBe(0);
      expect(ret.program.sourceType).toBe("commonjs");
      expect(ret.program.body[0].type).toBe("ReturnStatement");
    });

    test("sets lang as dts", () => {
      const code = "declare const foo";
      const ret = parseSync("test", code, { lang: "dts" });
      expect(ret.errors.length).toBe(0);
      expect((ret.program.body[0] as VariableDeclaration).declare).toBe(true);
    });
  });

  describe("TS properties", () => {
    const code = "let x;";

    const withTsFields: Program = {
      type: "Program",
      start: 0,
      end: 6,
      body: [
        {
          type: "VariableDeclaration",
          start: 0,
          end: 6,
          declarations: [
            {
              type: "VariableDeclarator",
              start: 4,
              end: 5,
              id: {
                type: "Identifier",
                start: 4,
                end: 5,
                name: "x",
                decorators: [],
                typeAnnotation: null,
                optional: false,
              },
              init: null,
              definite: false,
            },
          ],
          kind: "let",
          declare: false,
        },
      ],
      sourceType: "script",
      hashbang: null,
    };

    const withoutTsFields: Program = {
      type: "Program",
      start: 0,
      end: 6,
      body: [
        {
          type: "VariableDeclaration",
          start: 0,
          end: 6,
          declarations: [
            {
              type: "VariableDeclarator",
              start: 4,
              end: 5,
              id: {
                type: "Identifier",
                start: 4,
                end: 5,
                name: "x",
              },
              init: null,
            },
          ],
          kind: "let",
        },
      ],
      sourceType: "script",
      hashbang: null,
    };

    describe("included when", () => {
      it("filename has `.ts` extension", () => {
        const { program } = parseSync("test.ts", code);
        expect(program).toEqual(withTsFields);
      });

      it('`lang` option is "ts"', () => {
        const { program } = parseSync("test.js", code, { lang: "ts" });
        expect(program).toEqual(withTsFields);
      });

      it('`astType` option is "ts"', () => {
        const { program } = parseSync("test.js", code, { lang: "js", astType: "ts" });
        expect(program).toEqual(withTsFields);
      });
    });

    describe("not included when", () => {
      it("filename has `.js` extension", () => {
        const { program } = parseSync("test.js", code);
        expect(program).toEqual(withoutTsFields);
      });

      it('`lang` option is "js"', () => {
        const { program } = parseSync("test.ts", code, { lang: "js" });
        expect(program).toEqual(withoutTsFields);
      });

      it('`astType` option is "js"', () => {
        const { program } = parseSync("test.ts", code, { lang: "ts", astType: "js" });
        expect(program).toEqual(withoutTsFields);
      });
    });
  });

  it.each([false, true])(
    "omits type annotations from JS binding spans (rawTransfer: %s)",
    (rawTransfer) => {
      const code =
        "/* 🌼 */ const x: T = a, { y }: U = b, [z]: V = c; try {} catch (err: unknown) {}";
      const js = code.replace(/: (?:[TUV]|unknown)/g, (annotation) =>
        " ".repeat(annotation.length),
      );
      const { program, errors } = parseSync("test.ts", code, {
        astType: "js",
        range: true,
        rawTransfer,
      });
      expect(errors).toEqual([]);
      expect(program).toEqual(parseSync("test.js", js, { range: true }).program);
    },
  );

  it("`Infinity` is represented as `Infinity` number", () => {
    const ret = parseSync("test.js", "1e+350");
    expect(ret.errors.length).toBe(0);
    expect(ret.program.body.length).toBe(1);
    expect(ret.program.body[0]).toEqual({
      type: "ExpressionStatement",
      start: 0,
      end: 6,
      expression: {
        type: "Literal",
        start: 0,
        end: 6,
        value: Infinity,
        raw: "1e+350",
      },
    });
  });

  it("`BigIntLiteral` has `value` as `BigInt`", () => {
    const ret = parseSync("test.js", "123_456n");
    expect(ret.errors.length).toBe(0);
    expect(ret.program.body.length).toBe(1);
    expect(ret.program.body[0]).toEqual({
      type: "ExpressionStatement",
      start: 0,
      end: 8,
      expression: {
        type: "Literal",
        start: 0,
        end: 8,
        value: 123456n,
        raw: "123_456n",
        bigint: "123456",
      },
    });
  });

  describe("`StringLiteral`", () => {
    it("lone surrogates", () => {
      const ret = parseSync("test.js", ';"\\uD800\\uDBFF";');
      expect(ret.errors.length).toBe(0);
      expect(ret.program.body.length).toBe(2);
      expect(ret.program.body[1]).toEqual({
        type: "ExpressionStatement",
        start: 1,
        end: 16,
        expression: {
          type: "Literal",
          start: 1,
          end: 15,
          value: "\ud800\udbff",
          raw: '"\\uD800\\uDBFF"',
        },
      });
    });

    it("lossy replacement character", () => {
      const ret = parseSync("test.js", ';"�\\u{FFFD}";');
      expect(ret.errors.length).toBe(0);
      expect(ret.program.body.length).toBe(2);
      expect(ret.program.body[1]).toEqual({
        type: "ExpressionStatement",
        start: 1,
        end: 13,
        expression: {
          type: "Literal",
          start: 1,
          end: 12,
          value: "��",
          raw: '"�\\u{FFFD}"',
        },
      });
    });

    it("lone surrogates and lossy replacement characters", () => {
      const ret = parseSync("test.js", ';"�\\u{FFFD}\\uD800\\uDBFF�\\u{FFFD}";');
      expect(ret.errors.length).toBe(0);
      expect(ret.program.body.length).toBe(2);
      expect(ret.program.body[1]).toEqual({
        type: "ExpressionStatement",
        start: 1,
        end: 34,
        expression: {
          type: "Literal",
          start: 1,
          end: 33,
          value: "��\ud800\udbff��",
          raw: '"�\\u{FFFD}\\uD800\\uDBFF�\\u{FFFD}"',
        },
      });
    });
  });

  describe("`RegExpLiteral`", () => {
    it("has `value` as `RegExp` when valid regexp", () => {
      const ret = parseSync("test.js", "/abc/gu");
      expect(ret.errors.length).toBe(0);
      expect(ret.program.body.length).toBe(1);
      expect(ret.program.body[0]).toEqual({
        type: "ExpressionStatement",
        start: 0,
        end: 7,
        expression: {
          type: "Literal",
          start: 0,
          end: 7,
          value: /abc/gu,
          raw: "/abc/gu",
          regex: {
            pattern: "abc",
            flags: "gu",
          },
        },
      });
    });

    it("has `value` as `null` when invalid regexp", () => {
      const ret = parseSync("test.js", "/+/");
      expect(ret.errors.length).toBe(0);
      expect(ret.program.body.length).toBe(1);
      expect(ret.program.body[0]).toEqual({
        type: "ExpressionStatement",
        start: 0,
        end: 3,
        expression: {
          type: "Literal",
          start: 0,
          end: 3,
          value: null,
          raw: "/+/",
          regex: {
            pattern: "+",
            flags: "",
          },
        },
      });
    });
  });

  describe("`TemplateLiteral`", () => {
    it("lone surrogates", () => {
      const ret = parseSync("test.js", "`\\uD800\\uDBFF${x}\\uD800\\uDBFF`;");
      expect(ret.errors.length).toBe(0);
      expect(ret.program.body.length).toBe(1);
      expect(ret.program.body[0]).toEqual({
        type: "ExpressionStatement",
        start: 0,
        end: 31,
        expression: {
          type: "TemplateLiteral",
          start: 0,
          end: 30,
          expressions: [
            {
              type: "Identifier",
              start: 15,
              end: 16,
              name: "x",
            },
          ],
          quasis: [
            {
              type: "TemplateElement",
              start: 1,
              end: 13,
              value: {
                raw: "\\uD800\\uDBFF",
                cooked: "\ud800\udbff",
              },
              tail: false,
            },
            {
              type: "TemplateElement",
              start: 17,
              end: 29,
              value: {
                raw: "\\uD800\\uDBFF",
                cooked: "\ud800\udbff",
              },
              tail: true,
            },
          ],
        },
      });
    });

    it("lossy replacement character", () => {
      const ret = parseSync("test.js", "`�\\u{FFFD}${x}�\\u{FFFD}`;");
      expect(ret.errors.length).toBe(0);
      expect(ret.program.body.length).toBe(1);
      expect(ret.program.body[0]).toEqual({
        type: "ExpressionStatement",
        start: 0,
        end: 25,
        expression: {
          type: "TemplateLiteral",
          start: 0,
          end: 24,
          expressions: [
            {
              type: "Identifier",
              start: 12,
              end: 13,
              name: "x",
            },
          ],
          quasis: [
            {
              type: "TemplateElement",
              start: 1,
              end: 10,
              value: {
                raw: "�\\u{FFFD}",
                cooked: "��",
              },
              tail: false,
            },
            {
              type: "TemplateElement",
              start: 14,
              end: 23,
              value: {
                raw: "�\\u{FFFD}",
                cooked: "��",
              },
              tail: true,
            },
          ],
        },
      });
    });

    it("lone surrogates and lossy replacement characters", () => {
      const ret = parseSync("test.js", "`�\\u{FFFD}\\uD800${x}\\uDBFF�\\u{FFFD}`;");
      expect(ret.errors.length).toBe(0);
      expect(ret.program.body.length).toBe(1);
      expect(ret.program.body[0]).toEqual({
        type: "ExpressionStatement",
        start: 0,
        end: 37,
        expression: {
          type: "TemplateLiteral",
          start: 0,
          end: 36,
          expressions: [
            {
              type: "Identifier",
              start: 18,
              end: 19,
              name: "x",
            },
          ],
          quasis: [
            {
              type: "TemplateElement",
              start: 1,
              end: 16,
              value: {
                raw: "�\\u{FFFD}\\uD800",
                cooked: "��\ud800",
              },
              tail: false,
            },
            {
              type: "TemplateElement",
              start: 20,
              end: 35,
              value: {
                raw: "\\uDBFF�\\u{FFFD}",
                cooked: "\udbff��",
              },
              tail: true,
            },
          ],
        },
      });
    });
  });

  describe("`ImportDeclaration`", () => {
    describe("import defer", () => {
      it("ESTree", () => {
        const ret = parseSync("test.js", 'import defer * as ns from "x";');
        expect(ret.errors.length).toBe(0);
        expect(ret.program.body.length).toBe(1);
        expect(ret.program.body[0]).toEqual({
          type: "ImportDeclaration",
          start: 0,
          end: 30,
          specifiers: [
            {
              type: "ImportNamespaceSpecifier",
              start: 13,
              end: 20,
              local: { type: "Identifier", start: 18, end: 20, name: "ns" },
            },
          ],
          source: { type: "Literal", start: 26, end: 29, value: "x", raw: '"x"' },
          attributes: [],
          phase: "defer",
        });
      });

      it("TS-ESTree", () => {
        const ret = parseSync("test.ts", 'import defer * as ns from "x";');
        expect(ret.errors.length).toBe(0);
        expect(ret.program.body.length).toBe(1);
        expect(ret.program.body[0]).toEqual({
          type: "ImportDeclaration",
          start: 0,
          end: 30,
          specifiers: [
            {
              type: "ImportNamespaceSpecifier",
              start: 13,
              end: 20,
              local: {
                type: "Identifier",
                start: 18,
                end: 20,
                decorators: [],
                name: "ns",
                optional: false,
                typeAnnotation: null,
              },
            },
          ],
          source: { type: "Literal", start: 26, end: 29, value: "x", raw: '"x"' },
          attributes: [],
          phase: "defer",
          importKind: "value",
        });
      });
    });

    describe("import source", () => {
      it("ESTree", () => {
        const ret = parseSync("test.js", 'import source src from "x";');
        expect(ret.errors.length).toBe(0);
        expect(ret.program.body.length).toBe(1);
        expect(ret.program.body[0]).toEqual({
          type: "ImportDeclaration",
          start: 0,
          end: 27,
          specifiers: [
            {
              type: "ImportDefaultSpecifier",
              start: 14,
              end: 17,
              local: { type: "Identifier", start: 14, end: 17, name: "src" },
            },
          ],
          source: { type: "Literal", start: 23, end: 26, value: "x", raw: '"x"' },
          attributes: [],
          phase: "source",
        });
      });

      it("TS-ESTree", () => {
        const ret = parseSync("test.ts", 'import source src from "x";');
        expect(ret.errors.length).toBe(0);
        expect(ret.program.body.length).toBe(1);
        expect(ret.program.body[0]).toEqual({
          type: "ImportDeclaration",
          start: 0,
          end: 27,
          specifiers: [
            {
              type: "ImportDefaultSpecifier",
              start: 14,
              end: 17,
              local: {
                type: "Identifier",
                start: 14,
                end: 17,
                decorators: [],
                name: "src",
                optional: false,
                typeAnnotation: null,
              },
            },
          ],
          source: { type: "Literal", start: 23, end: 26, value: "x", raw: '"x"' },
          attributes: [],
          phase: "source",
          importKind: "value",
        });
      });
    });
  });

  describe("`ImportExpression`", () => {
    describe("import.defer()", () => {
      it("ESTree", () => {
        const ret = parseSync("test.js", 'import.defer("x");');
        expect(ret.errors.length).toBe(0);
        expect(ret.program.body.length).toBe(1);
        // @ts-expect-error - ignore
        expect(ret.program.body[0].expression).toEqual({
          type: "ImportExpression",
          start: 0,
          end: 17,
          source: { type: "Literal", start: 13, end: 16, value: "x", raw: '"x"' },
          options: null,
          phase: "defer",
        });
      });

      // This does *not* align with TS-ESLint.
      // See https://github.com/oxc-project/oxc/pull/11193.
      it("TS-ESTree", () => {
        const ret = parseSync("test.ts", 'import.defer("x");');
        expect(ret.errors.length).toBe(0);
        expect(ret.program.body.length).toBe(1);
        // @ts-expect-error - ignore
        expect(ret.program.body[0].expression).toEqual({
          type: "ImportExpression",
          start: 0,
          end: 17,
          source: { type: "Literal", start: 13, end: 16, value: "x", raw: '"x"' },
          options: null,
          phase: "defer",
        });
      });
    });

    describe("import.source()", () => {
      it("ESTree", () => {
        const ret = parseSync("test.js", 'import.source("x");');
        expect(ret.errors.length).toBe(0);
        expect(ret.program.body.length).toBe(1);
        // @ts-expect-error - ignore
        expect(ret.program.body[0].expression).toEqual({
          type: "ImportExpression",
          start: 0,
          end: 18,
          source: { type: "Literal", start: 14, end: 17, value: "x", raw: '"x"' },
          options: null,
          phase: "source",
        });
      });

      // This does *not* align with TS-ESLint.
      // See https://github.com/oxc-project/oxc/pull/11193.
      it("TS-ESTree", () => {
        const ret = parseSync("test.ts", 'import.source("x");');
        expect(ret.errors.length).toBe(0);
        expect(ret.program.body.length).toBe(1);
        // @ts-expect-error - ignore
        expect(ret.program.body[0].expression).toEqual({
          type: "ImportExpression",
          start: 0,
          end: 18,
          source: { type: "Literal", start: 14, end: 17, value: "x", raw: '"x"' },
          options: null,
          phase: "source",
        });
      });
    });
  });

  describe("hashbang", () => {
    it("is `null` when no hashbang", () => {
      const ret = parseSync("test.js", "let x;");
      expect(ret.errors.length).toBe(0);
      expect(ret.program.body.length).toBe(1);
      expect(ret.program.hashbang).toBeNull();
      expect(ret.comments).toHaveLength(0);
    });

    it("is defined when hashbang", () => {
      const ret = parseSync("test.js", "#!/usr/bin/env node\nlet x;");
      expect(ret.errors.length).toBe(0);
      expect(ret.program.body.length).toBe(1);
      expect(ret.program.hashbang).toEqual({
        type: "Hashbang",
        start: 0,
        end: 19,
        value: "/usr/bin/env node",
      });
    });

    it("is also recorded as a line comment in JS files", () => {
      const ret = parseSync("test.js", "#!/usr/bin/env node\nlet x; // foo");
      expect(ret.errors.length).toBe(0);
      expect(ret.program.body.length).toBe(1);
      expect(ret.comments).toHaveLength(2);
      expect(ret.comments[0]).toEqual({
        type: "Line",
        start: 0,
        end: 19,
        value: "/usr/bin/env node",
      });
    });

    it("is not recorded as a line comment in TS files", () => {
      const ret = parseSync("test.ts", "#!/usr/bin/env node\nlet x; // foo");
      expect(ret.errors.length).toBe(0);
      expect(ret.program.body.length).toBe(1);
      expect(ret.comments).toHaveLength(1);
      expect(ret.comments[0].value).toBe(" foo");
    });
  });

  describe("preserveParens", () => {
    it("should include parens when true", () => {
      let ret = parseSync("test.js", "(x)");
      expect((ret.program.body[0] as ExpressionStatement).expression.type).toBe(
        "ParenthesizedExpression",
      );

      ret = parseSync("test.ts", "type Foo = (x)");
      expect((ret.program.body[0] as TSTypeAliasDeclaration).typeAnnotation.type).toBe(
        "TSParenthesizedType",
      );
    });

    it("should omit parens when false", () => {
      const options = { preserveParens: false };
      let ret = parseSync("test.js", "(x)", options);
      expect((ret.program.body[0] as ExpressionStatement).expression.type).toBe("Identifier");

      ret = parseSync("test.ts", "type Foo = (x)", options);
      expect((ret.program.body[0] as TSTypeAliasDeclaration).typeAnnotation.type).toBe(
        "TSTypeReference",
      );
    });
  });

  describe("ranges", () => {
    it("should include range when true", () => {
      const ret = parseSync("test.js", "(x)", { range: true });
      expect(ret.program.body[0].start).toBe(0);
      expect(ret.program.body[0].range).toEqual([0, 3]);
    });

    it("should not include range when false", () => {
      const ret = parseSync("test.js", "(x)", { range: false });
      expect(ret.program.body[0].range).toBeUndefined();
    });

    it("should not include range by default", () => {
      const ret = parseSync("test.js", "(x)");
      expect(ret.program.body[0].range).toBeUndefined();
    });
  });
});

describe("UTF-16 span", () => {
  it("basic", async () => {
    const code = "'🤨'";
    const utf16 = await parse("test.js", code);
    expect(utf16.program.end).toMatchInlineSnapshot(`4`);
  });

  it("comment", async () => {
    const ret = await parse("test.js", `// ∞`);
    expect(ret.comments).toMatchInlineSnapshot(`
      [
        {
          "end": 4,
          "start": 0,
          "type": "Line",
          "value": " ∞",
        },
      ]
    `);
  });

  it("module record", async () => {
    const ret = await parse(
      "test.js",
      `"🤨";import x from "x"; export { x };import("y");import.meta.z`,
    );
    expect(ret.module).toMatchInlineSnapshot(`
      {
        "dynamicImports": [
          {
            "end": 48,
            "moduleRequest": {
              "end": 47,
              "start": 44,
            },
            "start": 37,
          },
        ],
        "hasModuleSyntax": true,
        "importMetas": [
          {
            "end": 60,
            "start": 49,
          },
        ],
        "staticExports": [
          {
            "end": 23,
            "entries": [
              {
                "end": 34,
                "exportName": {
                  "end": 34,
                  "kind": "Name",
                  "name": "x",
                  "start": 33,
                },
                "importName": {
                  "end": 13,
                  "kind": "Name",
                  "name": "default",
                  "start": 12,
                },
                "isType": false,
                "localName": {
                  "end": null,
                  "kind": "None",
                  "name": null,
                  "start": null,
                },
                "moduleRequest": {
                  "end": 22,
                  "start": 19,
                  "value": "x",
                },
                "start": 33,
              },
            ],
            "start": 5,
          },
        ],
        "staticImports": [
          {
            "end": 23,
            "entries": [
              {
                "importName": {
                  "end": 13,
                  "kind": "Default",
                  "name": null,
                  "start": 12,
                },
                "isType": false,
                "localName": {
                  "end": 13,
                  "start": 12,
                  "value": "x",
                },
              },
            ],
            "moduleRequest": {
              "end": 22,
              "start": 19,
              "value": "x",
            },
            "start": 5,
          },
        ],
      }
    `);
  });

  it("error", async () => {
    const ret = await parse("test.js", `"🤨";asdf asdf`);
    expect(ret.errors).toMatchInlineSnapshot(`
      [
        {
          "code": null,
          "codeframe": "
        x Expected a semicolon or an implicit semicolon after a statement, but found
        | none
         ,-[test.js:1:12]
       1 | "🤨";asdf asdf
         :          ^
         \`----
        help: Try inserting a semicolon here
      ",
          "helpMessage": "Try inserting a semicolon here",
          "labels": [
            {
              "end": 9,
              "message": null,
              "start": 9,
            },
          ],
          "message": "Expected a semicolon or an implicit semicolon after a statement, but found none",
          "severity": "Error",
        },
      ]
    `);
  });
});

describe("source text", () => {
  it("lone surrogate is replaced with lossy replacement character", async () => {
    // A JS string can contain a lone surrogate, which cannot be encoded as UTF-8.
    // It's replaced with U+FFFD when the source text is converted to UTF-8.
    const code = ';"a\ud800b";';
    for (const ret of [parseSync("test.js", code), await parse("test.js", code)]) {
      expect(ret.errors.length).toBe(0);
      expect(ret.program.body.length).toBe(2);
      expect(ret.program.body[1]).toEqual({
        type: "ExpressionStatement",
        start: 1,
        end: 7,
        expression: {
          type: "Literal",
          start: 1,
          end: 6,
          value: "a\ufffdb",
          raw: '"a\ufffdb"',
        },
      });
    }
  });

  it("throws if not a string", async () => {
    // @ts-expect-error Testing runtime validation
    expect(() => parseSync("test.js", 123)).toThrow("Source text must be a string");
    // @ts-expect-error Testing runtime validation
    await expect(parse("test.js", 123)).rejects.toThrow("Source text must be a string");
  });
});

describe("error", () => {
  const code = "asdf asdf";

  it("returns structured error", () => {
    const ret = parseSync("test.js", code);
    expect(ret.errors.length).toBe(1);
    delete ret.errors[0].codeframe;
    expect(ret.errors[0]).toStrictEqual({
      code: null,
      helpMessage: "Try inserting a semicolon here",
      labels: [
        {
          message: null,
          start: 4,
          end: 4,
        },
      ],
      message: "Expected a semicolon or an implicit semicolon after a statement, but found none",
      severity: "Error",
    });
  });

  it("renders raw-transfer diagnostics", () => {
    const standard = parseSync("test.js", code);
    const raw = parseSync("test.js", code, { rawTransfer: true });

    expect(raw.errors[0].codeframe).toBe(standard.errors[0].codeframe);
  });
});

describe("worker", () => {
  it("should run", async () => {
    const code = await new Promise((resolve, reject) => {
      const worker = new Worker("./test/worker.js");
      worker.on("error", (err) => {
        reject(err);
      });
      worker.on("exit", (code) => {
        resolve(code);
      });
    });
    expect(code).toBe(0);
  });
});

// `experimentalParent` option only has an effect with raw transfer,
// so presence of `parent` fields shows whether raw transfer was used.
//
// TODO: Remove these tests when support for deprecated `experimentalRawTransfer` option is removed.
describe("deprecated `experimentalRawTransfer` option", () => {
  // Mock `process.emitWarning`, to check deprecation warning is emitted, and prevent it being printed
  let emitWarning: MockInstance<typeof process.emitWarning>;

  beforeEach(() => {
    emitWarning = vi.spyOn(process, "emitWarning").mockImplementation(() => {});
  });

  afterEach(() => {
    emitWarning.mockRestore();
  });

  // Deprecation warning is only emitted once per process,
  // so this test must be the first in this file to use `experimentalRawTransfer` option
  it("enables raw transfer, and emits a deprecation warning once", async () => {
    const code = "let x = 1;";

    let ret = parseRawSync("test.js", code, {
      // @ts-expect-error - `experimentalRawTransfer` is deprecated, so is not in `ParserOptions` type
      experimentalRawTransfer: true,
      experimentalParent: true,
    });
    expect(ret.errors.length).toBe(0);
    expect(ret.program.body[0].parent).toBe(ret.program);

    ret = await parseRaw("test.js", code, {
      // @ts-expect-error - `experimentalRawTransfer` is deprecated, so is not in `ParserOptions` type
      experimentalRawTransfer: true,
      experimentalParent: true,
    });
    expect(ret.errors.length).toBe(0);
    expect(ret.program.body[0].parent).toBe(ret.program);

    expect(emitWarning).toHaveBeenCalledTimes(1);
    expect(emitWarning).toHaveBeenCalledWith(
      "`experimentalRawTransfer` option is deprecated. Use `rawTransfer` option instead.",
      { type: "DeprecationWarning", code: "OXC_PARSER_EXPERIMENTAL_RAW_TRANSFER" },
    );
  });

  it("is overridden by `rawTransfer` option", () => {
    const code = "let x = 1;";

    const ret = parseRawSync("test.js", code, {
      rawTransfer: false,
      // @ts-expect-error - `experimentalRawTransfer` is deprecated, so is not in `ParserOptions` type
      experimentalRawTransfer: true,
      experimentalParent: true,
    });
    expect(ret.errors.length).toBe(0);
    expect(ret.program.body[0]).not.toHaveProperty("parent");
  });
});

describe("experimentalComments", () => {
  it.each([false, true])(
    "attaches by owner without changing the flat list (rawTransfer=%s)",
    async (rawTransfer) => {
      const source = "#!/bin/js\n// 😀\nconst x = /* #__PURE__ */ f([/*inside*/]); // tail";
      const options = { rawTransfer, range: true, showSemanticErrors: true };
      const plain = parseSync("x.js", source, options);
      expect(plain.program).not.toHaveProperty("comment");
      expect(plain.program.body[0]).not.toHaveProperty("comment");

      const result = await parse("x.js", source, { ...options, experimentalComments: true });
      expect(result.comments).toEqual(plain.comments);
      expect(result.program.comment).toBeNull();
      expect(result.program.hashbang?.comment).toBeNull();
      const declaration = result.program.body[0] as VariableDeclaration;
      expect(declaration.comment?.leading).toEqual([
        {
          type: "Line",
          value: " 😀",
          start: 10,
          end: 15,
          range: [10, 15],
          precededByNewline: true,
          followedByNewline: true,
          isLegal: false,
        },
      ]);
      expect(declaration.comment?.trailing[0].value).toBe(" tail");
      const { id, init } = declaration.declarations[0];
      expect(id.comment).toBeNull();
      expect(init?.comment).toEqual({
        leading: [expect.objectContaining({ type: "Block", value: " #__PURE__ " })],
        trailing: [],
        dangling: [],
      });
      expect(init?.type === "CallExpression" && init.arguments[0].comment?.dangling[0].value).toBe(
        "inside",
      );
      expect(parseSync("x.js", source, options).program).toEqual(plain.program);
    },
  );

  it.each([false, true])(
    "exposes comment layout and legal notices (rawTransfer=%s)",
    (rawTransfer) => {
      const { program, comments } = parseSync(
        "x.js",
        "a();\r\n/* one */ /*! two */\u2028/** @license */ b(); // tail",
        { rawTransfer, experimentalComments: true },
      );
      expect(program.body[1].comment).toMatchObject({
        leading: [
          { precededByNewline: true, followedByNewline: false, isLegal: false },
          { precededByNewline: false, followedByNewline: true, isLegal: true },
          { precededByNewline: true, followedByNewline: false, isLegal: true },
        ],
        trailing: [{ precededByNewline: false, followedByNewline: true, isLegal: false }],
      });
      expect(comments[0]).toEqual({ type: "Block", value: " one ", start: 6, end: 15 });
      const only = parseSync("x.js", "/* only */", { rawTransfer, experimentalComments: true });
      expect(only.program.comment?.dangling[0]).toMatchObject({
        precededByNewline: true,
        followedByNewline: false,
        isLegal: false,
      });
    },
  );

  it.each([false, true])("keeps annotations in source order (rawTransfer=%s)", (rawTransfer) => {
    const { program } = parseSync(
      "x.js",
      "const x = /* before */ /*#__PURE__*/ /* after */ f(); /*#__NO_SIDE_EFFECTS__*/ function g() {}",
      { experimentalComments: true, rawTransfer },
    );
    const declaration = program.body[0] as VariableDeclaration;
    expect(
      declaration.declarations[0].init?.comment?.leading.map((comment) => comment.value),
    ).toEqual([" before ", "#__PURE__", " after "]);
    expect(program.body[1].comment?.leading[0].value).toBe("#__NO_SIDE_EFFECTS__");
  });

  it.each(["x.js", "x.ts"])("agrees across transfers for %s", (filename) => {
    for (const range of [false, true]) {
      const options = { range, experimentalComments: true };
      for (const source of [
        "/*only*/",
        "function f(/*params*/) {return /*a*/ (x /*b*/ + /*c*/ 2n)}",
        "const a = [/*hole*/, /a/g]; import.meta.url;",
        "function f([/*first*/, [/*nested*/, x], /*last*/, y]) {}",
        "const a = [/*first*/, [/*nested*/, x], /*last*/, y];",
        "const x = { /*one*/ a, b: /*two*/ 2 };",
      ]) {
        const json = parseSync(filename, source, options);
        const raw = parseSync(filename, source, { ...options, rawTransfer: true });
        expect(raw.program).toEqual(json.program);
      }
    }
  });

  it.each(["x.js", "x.ts"])("attaches leading comments to both parameters in %s", (filename) => {
    const source = "function f(/*a*/ x, /*b*/ ...rest) { /*empty*/ }";
    for (const range of [false, true]) {
      const options = { range, experimentalComments: true };
      const json = parseSync(filename, source, options);
      const raw = parseSync(filename, source, { ...options, rawTransfer: true });
      expect(raw.program).toEqual(json.program);
      expect(json.program.body[0]).toMatchObject({
        type: "FunctionDeclaration",
        params: [
          { type: "Identifier", comment: { leading: [{ value: "a" }] } },
          { type: "RestElement", comment: { leading: [{ value: "b" }] } },
        ],
      });
    }
  });

  it.each([false, true])("keeps owners flattened by ESTree (rawTransfer=%s)", (rawTransfer) => {
    const source = `
      import item from "x" with { /*attrs*/ };
      function empty(/*params*/) {}
      function f(/*first*/ x /*last*/, /*rest*/ .../*binding*/ xs) {}
      try {} catch (/*error*/ e) {}
      const [/*one*/, /*two*/, b] = [/*hole*/, 2, 3];
    `;
    for (const filename of ["x.js", "x.ts"]) {
      const { program, errors } = parseSync(filename, source, {
        experimentalComments: true,
        rawTransfer,
      });
      expect(errors).toEqual([]);
      expect(program.comment).toBeNull();
      expect(program.body).toMatchObject([
        { comment: { dangling: [{ value: "attrs" }] } },
        { comment: { dangling: [{ value: "params" }] }, params: [] },
        {
          params: [
            { comment: { leading: [{ value: "first" }], trailing: [{ value: "last" }] } },
            {
              comment: { leading: [{ value: "rest" }] },
              argument: { comment: { leading: [{ value: "binding" }] } },
            },
          ],
        },
        { handler: { param: { comment: { leading: [{ value: "error" }] } } } },
        {
          declarations: [
            {
              id: {
                comment: { dangling: [{ value: "one" }, { value: "two" }] },
                elements: [null, null, { name: "b" }],
              },
              init: {
                comment: { dangling: [{ value: "hole" }] },
                elements: [null, { value: 2 }, { value: 3 }],
              },
            },
          ],
        },
      ]);
    }
  });

  it.each([false, true])("keeps nested namespace owners (rawTransfer=%s)", (rawTransfer) => {
    const { program } = parseSync("x.ts", "namespace a./*b*/b./*c*/c {}", {
      experimentalComments: true,
      rawTransfer,
    });
    expect(program.body[0]).toMatchObject({
      id: {
        type: "TSQualifiedName",
        left: { comment: { leading: [{ value: "b" }] } },
        comment: { leading: [{ value: "c" }] },
      },
    });
  });

  it.each([false, true])("keeps JSX component name owners (rawTransfer=%s)", (rawTransfer) => {
    const { program } = parseSync("x.jsx", "<Foo /* name */ />", {
      experimentalComments: true,
      rawTransfer,
    });
    const { expression } = program.body[0] as ExpressionStatement;
    expect(
      expression.type === "JSXElement" && expression.openingElement.name.comment?.trailing[0].value,
    ).toBe(" name ");
  });

  it.each([false, true])(
    "keeps node comments independent of the flat list (rawTransfer=%s)",
    (rawTransfer) => {
      const result = parseSync("x.js", "// original\nf();", {
        rawTransfer,
        experimentalComments: true,
      });
      result.comments[0].value = "edited";
      expect(result.program.body[0].comment?.leading[0].value).toBe(" original");
    },
  );

  it("supports parent pointers and synthetic nodes", () => {
    const { program } = parseRawSync("x.js", "/*c*/ import.meta;", {
      experimentalParent: true,
      experimentalComments: true,
      rawTransfer: true,
    });
    const statement = program.body[0] as ExpressionStatement;
    expect(statement.parent).toBe(program);
    expect(statement.comment?.leading[0].value).toBe("c");
    expect(
      statement.expression.type === "MetaProperty" && statement.expression.meta.comment,
    ).toBeNull();
  });
});
