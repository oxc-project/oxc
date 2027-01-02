import { describe, it, expect } from "vitest";
import {
  PATH_REGEXP,
  NORMALIZED_REPO_ROOT,
  FIXTURES_SUBPATH,
  normalizeStdout,
  convertSubPath,
  convertFixturesSubPath,
} from "./utils.ts";

describe("PATH_REGEXP", () => {
  const root = NORMALIZED_REPO_ROOT;
  const file = `${root}/file.js`;

  it.each([
    [`Error at ${root} in file`, root],
    [`Error at ${root}/ in file`, `${root}/`],
    [`Error at ${root}/apps/oxlint/test in file`, `${root}/apps/oxlint/test`],
    [`${file}: error`, `${file}:`],
    [`File is at ${root}`, root],
    [`Error at ${file}`, file],
    [`${file} is here`, file],
    [`at function (${file}:1:1)`, `${file}:1:1`],
    [`${file}abc`, `${file}abc`],
  ])("extracts the path from %s", (input, expected) => {
    expect(input.match(PATH_REGEXP)).toEqual([expected]);
  });

  it.each(["'", '"', "`"])("matches paths delimited by %s", (quote) => {
    const quoted = quote + file + quote;
    expect(`path is ${quoted}`.match(PATH_REGEXP)).toEqual([file]);
    expect(`${quoted} is here`.match(PATH_REGEXP)).toEqual([file]);
  });

  it("matches two paths separated by space", () => {
    expect(`${root}/a.js ${root}/b.js`.match(PATH_REGEXP)).toEqual([
      `${root}/a.js`,
      `${root}/b.js`,
    ]);
  });

  it("ignores paths preceded by alphanumeric characters", () => {
    expect(`abc${file}`.match(PATH_REGEXP)).toBeNull();
  });
});

describe("convertFixturesSubPath", () => {
  it.each([
    ["/my-fixture/file.js", "<fixture>/file.js"],
    ["/my-fixture/src/nested/file.js", "<fixture>/src/nested/file.js"],
    ["/my-fixture", "<fixture>"],
    ["/other-fixture/file.js", "<fixtures>/other-fixture/file.js"],
    ["/other-fixture", "<fixtures>/other-fixture"],
    ["/my-fixture-extra/file.js", "<fixtures>/my-fixture-extra/file.js"],
  ])("converts %s to %s", (input, expected) => {
    expect(convertFixturesSubPath(input, "my-fixture")).toBe(expected);
  });
});

describe("convertSubPath", () => {
  it.each([
    [`${FIXTURES_SUBPATH}/my-fixture/file.js`, "<fixture>/file.js"],
    [FIXTURES_SUBPATH, "<fixtures>"],
    [`${FIXTURES_SUBPATH}/other-fixture/file.js`, "<fixtures>/other-fixture/file.js"],
    [`${FIXTURES_SUBPATH}-extra/file.js`, `<root>${FIXTURES_SUBPATH}-extra/file.js`],
    ["/crates/oxc_linter/src/lib.rs", "<root>/crates/oxc_linter/src/lib.rs"],
  ])("converts %s to %s", (input, expected) => {
    expect(convertSubPath(input, "my-fixture")).toBe(expected);
  });
});

describe("normalizeStdout", () => {
  const fixtureName = "test-fixture";

  it.each([
    ["line1\r\nline2\r\n", "line1\nline2\n"],
    ["line1\rline2\r", "line1\nline2\n"],
    ["\n\nline1\nline2\n\n", "line1\nline2\n"],
    ["", ""],
    ["\n\n\n", ""],
  ])("normalizes line breaks in %j", (input, expected) => {
    expect(normalizeStdout(input, fixtureName, false)).toBe(expected);
  });

  it.each([
    ["123ms", "4 files with 10 rules", 2],
    ["1.23s", "1 file with 5 rules", 8],
    ["456us", "2 files with 3 rules", 4],
    ["789ns", "1 file with 1 rules", 1],
    ["100ms", "3 files", 4],
  ] as const)(
    "normalizes %s and the thread count only on the final line",
    (time, counts, threads) => {
      const line = `Finished in ${time} on ${counts} using ${threads} threads.`;
      expect(normalizeStdout(`${line}\n${line}`, fixtureName, false)).toBe(
        `${line}\nFinished in Xms on ${counts} using X threads.\n`,
      );
    },
  );

  it("keeps fixture stack frames and drops external frames and cache keys", () => {
    const url = new URL("./fixtures/test-fixture/plugin.js", import.meta.url);
    const input = [
      "Error: invalid rule",
      `    at run (${url.href}?cache=123:4:5)`,
      "    at internal (node:internal/modules:1:2)",
      `    at ${NORMALIZED_REPO_ROOT}${FIXTURES_SUBPATH}/other/index.js:3:4`,
    ];
    expect(normalizeStdout(input.join("\n"), fixtureName, false)).toBe(
      "Error: invalid rule\n    at run (<fixture>/plugin.js:4:5)\n    at <fixtures>/other/index.js:3:4\n",
    );
  });

  describe("path normalization", () => {
    it("rejoins a wrapped fixture path without merging the next diagnostic line", () => {
      const dir = `${NORMALIZED_REPO_ROOT}${FIXTURES_SUBPATH}/${fixtureName}`;
      const input = `  | imported from ${dir}/\n  | vite.config.ts\n  | More details`;
      expect(normalizeStdout(input, fixtureName, false)).toBe(
        "  | imported from <fixture>/vite.config.ts\n  | More details\n",
      );
    });

    it("keeps separate diagnostic lines after a trailing slash", () => {
      const input = "  | Expected /foo/\n  | Received bar\n";
      expect(normalizeStdout(input, fixtureName, false)).toBe(input);
    });

    it("replaces repo root path with <root>", () => {
      const result = normalizeStdout(
        `Error at ${NORMALIZED_REPO_ROOT}/crates/file.rs`,
        fixtureName,
        false,
      );
      expect(result).toBe("Error at <root>/crates/file.rs\n");
    });

    it("replaces bare repo root with <root>", () => {
      const result = normalizeStdout(`Path is ${NORMALIZED_REPO_ROOT}`, fixtureName, false);
      expect(result).toBe("Path is <root>\n");
    });

    it("replaces fixture path with <fixture>", () => {
      const result = normalizeStdout(
        `Error in ${NORMALIZED_REPO_ROOT}${FIXTURES_SUBPATH}/test-fixture/file.js`,
        fixtureName,
        false,
      );
      expect(result).toBe("Error in <fixture>/file.js\n");
    });

    it("replaces fixtures directory with <fixtures>", () => {
      const result = normalizeStdout(
        `Directory is ${NORMALIZED_REPO_ROOT}${FIXTURES_SUBPATH}`,
        fixtureName,
        false,
      );
      expect(result).toBe("Directory is <fixtures>\n");
    });

    it("replaces other fixture path with <fixtures>/name", () => {
      const result = normalizeStdout(
        `Error in ${NORMALIZED_REPO_ROOT}${FIXTURES_SUBPATH}/other-fixture/file.js`,
        fixtureName,
        false,
      );
      expect(result).toBe("Error in <fixtures>/other-fixture/file.js\n");
    });

    it("handles paths in parentheses", () => {
      const result = normalizeStdout(
        `at function (${NORMALIZED_REPO_ROOT}/file.js:1:1)`,
        fixtureName,
        false,
      );
      expect(result).toBe("at function (<root>/file.js:1:1)\n");
    });

    it("handles paths in quotes", () => {
      const result = normalizeStdout(
        `path is "${NORMALIZED_REPO_ROOT}/file.js"`,
        fixtureName,
        false,
      );
      expect(result).toBe('path is "<root>/file.js"\n');
    });

    it("handles multiple paths in one line", () => {
      const result = normalizeStdout(
        `From ${NORMALIZED_REPO_ROOT}/a.js to ${NORMALIZED_REPO_ROOT}/b.js`,
        fixtureName,
        false,
      );
      expect(result).toBe("From <root>/a.js to <root>/b.js\n");
    });
  });

  describe("ESLint output formatting", () => {
    it("aligns short messages and leaves at least four spaces after long ones", () => {
      const short = "  1:5  error  Unexpected var";
      const long = short + " in a function that declares multiple variables";
      const input = `${short}  plugin/no-var\n${long}  plugin/no-var`;
      expect(normalizeStdout(input, fixtureName, true)).toBe(
        `${short.padEnd(60)}plugin/no-var\n${long}    plugin/no-var\n`,
      );
      expect(normalizeStdout(input, fixtureName, false)).toBe(input + "\n");
    });
  });
});
