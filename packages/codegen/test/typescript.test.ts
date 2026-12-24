// TypeScript conformance.
//
// Tests this package prints every TypeScript fixture exactly as Rust `oxc_codegen` prints it.
//
// A TypeScript test file can hold several units, separated by `// @filename:` directives,
// each with its own language and module setting. `makeUnitsFromTest` splits them out,
// and every unit is checked.

import { readdir, readFile } from "node:fs/promises";
import { join as pathJoin } from "node:path";
import { describe, it } from "vitest";

import { checkFixture, langOf, TS_CASES_DIR_PATH } from "./utils/common.ts";
import { makeUnitsFromTest } from "./utils/typescript-make-units-from-test.ts";

// The two directories which hold the test cases.
// The rest of `tests/cases` is editor scenarios and multi-file projects, which are not
// standalone sources. This is the same pair `tasks/coverage` takes its TypeScript suite from.
const CASE_DIR_NAMES = ["compiler", "conformance"];

// Every extension `makeUnitsFromTest` knows how to give a source type to
const EXTENSION_REGEX = /\.([cm]?[jt]sx?)$/;

const fixturePaths = (
  await Promise.all(
    CASE_DIR_NAMES.map(async (dirName) => {
      const paths = await readdir(pathJoin(TS_CASES_DIR_PATH, dirName), { recursive: true });
      return paths.filter((path) => EXTENSION_REGEX.test(path)).map((path) => `${dirName}/${path}`);
    }),
  )
)
  .flat()
  .sort();

const SKIPPED_PATHS = new Set([
  // `oxc-parser` deserializes the AST with recursive JS functions, and these fixtures nest binary
  // expressions deeply enough to overflow the stack. They sit right on the limit, so they fail
  // intermittently rather than every time. That is a limit of the parser rather than the printer.
  "compiler/binderBinaryExpressionStress.ts",
  "compiler/binderBinaryExpressionStressJs.ts",
  // Rust preserves the raw brace-escaped surrogate spelling, while the JS printer receives the
  // decoded string value and prints the equivalent code point.
  "compiler/braceEscapedSurrogatePairLiteralType.ts",
]);

// Scope exceptions to the affected unit in multi-file fixtures.
const SKIPPED_COMMENT_UNITS = new Set([
  // Import/export clauses and their parent share dangling comments in ESTree.
  "compiler/importExportInternalComments.ts:index.ts",
  "conformance/importSource/importSource8.ts:b.ts",
  // Comments between decorators and class modifiers print on different lines.
  "conformance/esDecorators/classDeclaration/esDecorators-classDeclaration-commentPreservation.ts:file1.ts",
  "conformance/esDecorators/classDeclaration/esDecorators-classDeclaration-commentPreservation.ts:file3.ts",
  "conformance/esDecorators/classExpression/esDecorators-classExpression-commentPreservation.ts",
]);

// Stripping parens can move a comment outside a cast or change its owner.
const NEEDS_PARENS = new Set([
  "compiler/commentOnParenthesizedExpressionOpenParen1.ts",
  "compiler/commentsAfterFunctionExpression1.ts",
  "compiler/parenthesizedExpressionInternalComments.ts",
]);

describe.concurrent.each([false, true])("TypeScript (comments=%s)", (comments) => {
  // oxlint-disable-next-line vitest/expect-expect
  it.for(fixturePaths)("%s", async (path, ctx) => {
    if (SKIPPED_PATHS.has(path)) ctx.skip();

    let sourceText = await readFile(pathJoin(TS_CASES_DIR_PATH, path), "utf8");
    // Trim off UTF-8 BOM
    if (sourceText.charCodeAt(0) === 0xfeff) sourceText = sourceText.slice(1);

    const { tests } = makeUnitsFromTest(path, sourceText);

    let checked = 0;
    for (const { name, content, sourceType } of tests) {
      let modes: boolean[] | undefined;
      if (comments) {
        const unit = path.endsWith(`/${name}`) ? path : `${path}:${name}`;
        if (SKIPPED_COMMENT_UNITS.has(unit)) continue;
        if (NEEDS_PARENS.has(unit)) modes = [true];
        // The JS printer retains an extra pair of parens around the commented expression.
        if (unit === "compiler/parenthesizedSatisfiesExpressionWithComments.ts") modes = [false];
      }
      const lang = langOf(sourceType.typescript, sourceType.jsx);

      // Always a TS-shaped AST, even for the `.js` units. The TypeScript suite has fixtures
      // which put TS syntax in a `.js` file on purpose, and Oxc's Rust parser keeps and prints it,
      // so the JS side has to be able to see it too.
      const checkedUnit = checkFixture(
        name,
        content,
        lang,
        sourceType.module ? "module" : "unambiguous",
        "ts",
        comments,
        modes,
      );
      if (checkedUnit) checked++;
    }

    // All units failed to parse or were skipped for this comment mode.
    if (checked === 0) ctx.skip();
  });
});
