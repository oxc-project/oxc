// Test262 conformance.
//
// Tests this package prints every Test262 fixture exactly as Rust `oxc_codegen` prints it.

import { readdir, readFile } from "node:fs/promises";
import { join as pathJoin } from "node:path";
import { describe, it } from "vitest";

import { checkFixture, TEST262_DIR_PATH, test262SourceType } from "./utils/common.ts";

// Test262 keeps its fixtures' shared helpers in `harness`, which are not test cases
const fixturePaths = (await readdir(TEST262_DIR_PATH, { recursive: true }))
  .filter((path) => path.endsWith(".js") && !path.startsWith("harness/"))
  .sort();

// Keep these exact paths so new cases in the same directories still run.
const SKIPPED_COMMENT_PATHS = new Set([
  // ESTree collapses the parameter list and function modifiers onto the function.
  // The original positions of comments between those tokens are ambiguous.
  "built-ins/Function/prototype/toString/arrow-function.js",
  "built-ins/Function/prototype/toString/async-arrow-function.js",
  "built-ins/Function/prototype/toString/async-function-declaration.js",
  "built-ins/Function/prototype/toString/async-function-expression.js",
  "built-ins/Function/prototype/toString/async-generator-declaration.js",
  "built-ins/Function/prototype/toString/async-generator-expression.js",
  "built-ins/Function/prototype/toString/async-generator-method-class-expression-static.js",
  "built-ins/Function/prototype/toString/async-generator-method-class-expression.js",
  "built-ins/Function/prototype/toString/async-generator-method-class-statement-static.js",
  "built-ins/Function/prototype/toString/async-generator-method-class-statement.js",
  "built-ins/Function/prototype/toString/async-generator-method-object.js",
  "built-ins/Function/prototype/toString/function-declaration-non-simple-parameter-list.js",
  "built-ins/Function/prototype/toString/function-declaration.js",
  "built-ins/Function/prototype/toString/function-expression.js",
  "built-ins/Function/prototype/toString/generator-function-declaration.js",
  "built-ins/Function/prototype/toString/generator-function-expression.js",
  "built-ins/Function/prototype/toString/generator-method.js",
  "built-ins/Function/prototype/toString/line-terminator-normalisation-CR-LF.js",
  "built-ins/Function/prototype/toString/line-terminator-normalisation-CR.js",
  "built-ins/Function/prototype/toString/line-terminator-normalisation-LF.js",
  // Consecutive elisions are null, with no spans to distinguish their comments.
  "staging/sm/Array/join-01.js",
  "staging/sm/JSON/stringify-replacer-array-trailing-holes.js",
  // JS keeps comments attached to a hashbang in an otherwise empty program. Rust drops them.
  "language/comments/hashbang/module.js",
  "language/comments/hashbang/not-empty.js",
]);

describe.concurrent.each([false, true])("test262 (comments=%s)", (comments) => {
  // oxlint-disable-next-line vitest/expect-expect
  it.for(fixturePaths)("%s", async (path, ctx) => {
    if (comments && SKIPPED_COMMENT_PATHS.has(path)) ctx.skip();
    const sourceText = await readFile(pathJoin(TEST262_DIR_PATH, path), "utf8");
    // With explicit parens the leading comment moves inside the computed key's sequence.
    const modes =
      comments && path === "staging/sm/PrivateName/nested-class-in-computed-property-key.js"
        ? [false]
        : undefined;
    const sourceType = test262SourceType(sourceText);
    if (!checkFixture(path, sourceText, "js", sourceType, undefined, comments, modes)) ctx.skip();
  });
});
