import { join } from "node:path";
import { describe, expect, it } from "vite-plus/test";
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
});
