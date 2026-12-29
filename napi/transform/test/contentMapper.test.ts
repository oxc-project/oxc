import { describe, expect, it } from "vitest";

import { mappedIsolatedDeclarationSync } from "../index";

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
