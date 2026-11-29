import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { lintMultiWorkspaceFixture } from "../utils";

const FIXTURES_DIR = join(import.meta.dirname, "fixtures");

describe("LSP multi workspace linting", () => {
  describe("basic linting", () => {
    it.each([
      {
        name: "default-both",
        paths: [
          { path: "default-both/workspace1/test.ts", languageId: "typescript" },
          { path: "default-both/workspace2/test.ts", languageId: "typescript" },
        ],
      },
      {
        name: "config-default-both",
        paths: [
          { path: "config-default-both/workspace1/test.ts", languageId: "typescript" },
          { path: "config-default-both/workspace2/test.ts", languageId: "typescript" },
        ],
      },
      {
        name: "different-severity",
        paths: [
          { path: "different-severity/workspace1/test.ts", languageId: "typescript" },
          { path: "different-severity/workspace2/test.ts", languageId: "typescript" },
        ],
      },
      {
        name: "different-js-plugin",
        paths: [
          { path: "different-js-plugin/workspace1/test.js", languageId: "javascript" },
          { path: "different-js-plugin/workspace2/test.js", languageId: "javascript" },
        ],
      },
    ])("should handle $name", async ({ paths }) => {
      expect(await lintMultiWorkspaceFixture(FIXTURES_DIR, paths)).toMatchSnapshot();
    });
  });

  // Each workspace folder's linter has its own fixed-size allocator pool, but the JS plugins
  // code identifies buffers by a process-wide ID. If the same ID is reused by another pool,
  // a JS plugin rule can run against the AST of a file from a different workspace folder.
  // `workspace1/clean.js` has no `debugger` statement, so the JS plugin rule must report
  // nothing for it, even after `workspace2/test.js` was linted.
  // See https://github.com/oxc-project/oxc/issues/30522.
  it("should not run a JS plugin rule on another workspace's AST when buffer IDs collide", async () => {
    const paths = [
      { path: "same-js-plugin/workspace1/test.js", languageId: "javascript" },
      { path: "same-js-plugin/workspace2/test.js", languageId: "javascript" },
      { path: "same-js-plugin/workspace1/clean.js", languageId: "javascript" },
    ];
    expect(await lintMultiWorkspaceFixture(FIXTURES_DIR, paths)).toMatchSnapshot();
  });
});
