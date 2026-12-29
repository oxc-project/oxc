import { SourceMap } from "node:module";

import { describe, expect, it } from "vitest";

import { mappedIsolatedDeclarationSync, mappedTransformSync } from "../index";

describe("mapped isolated declaration", () => {
  // A language whose files are a title line and a TypeScript expression.
  const source = "é😀\n[1, { a: x }]";
  const map = (expression: string, type = "") => {
    const prefix = `/** é😀 */\nexport const value${type} = `;
    const start = source.indexOf(expression);
    return {
      text: prefix + expression,
      extension: ".ts",
      mappings: [
        [4, 3, 0, 3, 0],
        [prefix.length, expression.length, start, expression.length, 0, 1],
      ],
    };
  };

  it("generates declarations", () => {
    expect(mappedIsolatedDeclarationSync("a.title", source, map("1", ": number"))).toEqual({
      code: "/** é😀 */\nexport declare const value: number;\n",
      errors: [],
    });
  });

  it("reports errors at UTF-16 positions of the original file", () => {
    const { errors } = mappedIsolatedDeclarationSync("a.title", source, map("{ a: x }"));
    expect(errors).toHaveLength(1);
    const [{ start, end }] = errors[0].labels;
    expect(source.slice(start, end)).toBe("x");
    expect(errors[0].codeframe).toContain("a.title:2:10");
  });

  it("reports errors of the mapper", () => {
    const { errors } = mappedIsolatedDeclarationSync("a.title", source, {
      ...map("1"),
      diagnostics: [{ messageText: "bad title", start: 1, length: 2, code: 7 }],
    });
    expect(errors).toMatchObject([{ message: "bad title", labels: [{ start: 1, end: 3 }] }]);
  });

  it("reports supplemental files", () => {
    const { errors } = mappedIsolatedDeclarationSync("a.title", source, {
      ...map("1"),
      supplemental: [{ text: "", extension: ".ts" }],
    });
    expect(errors[0].message).toContain("not supported");
  });

  it("throws for invalid mappings", () => {
    const mapped = { ...map("1"), mappings: [[0, 1, 0, 1, 0]] };
    expect(() => mappedIsolatedDeclarationSync("a.title", source, mapped)).toThrow(/verbatim/);
    expect(() =>
      mappedIsolatedDeclarationSync("a.title", source, { ...mapped, mappings: [[0]] }),
    ).toThrow(/malformed/);
  });
});

describe("mapped transform", () => {
  const source = "é😀\n<a> 😀 {x} {y + 1}";
  const generate = (expression: string) => {
    const prefix = 'const s: string = "é😀";\n/* 😀 */ f(';
    const start = source.indexOf(expression);
    return {
      text: `${prefix}${expression} as number);\ng();\n`,
      extension: ".ts",
      mappings: [[prefix.length, expression.length, start, expression.length, 0]],
    };
  };

  it("maps the output to the original file", () => {
    const { code, map, errors } = mappedTransformSync("a.title", source, generate("y + 1"), {
      sourcemap: true,
    });
    expect(errors).toEqual([]);
    expect(map).toMatchObject({ sources: ["a.title"], sourcesContent: [source] });

    const sourceMap = new SourceMap(map as never);
    const lines: string[] = code.split("\n");
    const find = (text: string) => {
      const line = lines.findIndex((content) => content.includes(text));
      return sourceMap.findEntry(line, lines[line].indexOf(text));
    };
    expect(find("y + 1")).toMatchObject({
      originalLine: 1,
      originalColumn: source.split("\n")[1].indexOf("y + 1"),
    });
    expect(find("g()")).toMatchObject({ originalLine: undefined });
  });

  it("reports errors at UTF-16 positions of the original file", () => {
    const { errors } = mappedTransformSync("a.title", source, generate("{x} {y"));
    const [{ start }] = errors[0].labels;
    expect(source.slice(start)).toMatch(/^[{y]/);
    expect(errors[0].codeframe).toContain("a.title:2:");
  });

  it("leaves supplemental files to the caller", () => {
    const mapped = { ...generate("x"), supplemental: [{ text: "a {}", extension: ".css" }] };
    expect(mappedTransformSync("a.title", source, mapped).errors).toEqual([]);
  });

  it("transforms with the given options", () => {
    const mapped = { text: "a ** 2;", extension: ".js" };
    expect(mappedTransformSync("a.title", source, mapped, { target: "es2015" }).code).toBe(
      "Math.pow(a, 2);\n",
    );
  });
});
