// Test that `RuleTester` can parse source text which is too large to fit in the initially committed
// region of the raw transfer buffer.
//
// On Linux and Windows, memory in the raw transfer buffer is committed lazily.
// Only the end of the buffer is committed initially - 64 KiB on Linux, 16 KiB on Windows,
// which fits source text of up to about 21,800 characters on Linux, or 5,400 on Windows.
// Before writing longer source text into the buffer, `parse` calls `commitBuffer` to commit
// more memory.
// On other platforms, the OS commits memory on demand, so `commitBuffer` is never called.
//
// This test file runs in a separate process (via Vitest's `forks` pool), so it gets a fresh buffer.
// The buffer's committed region only grows. If other tests had used the same buffer first,
// they could have committed enough memory already, and then `commitBuffer` would not be called.

import { expect, it, vi } from "vite-plus/test";
import { commitBuffer } from "../src-js/bindings.js";
import { RuleTester } from "../src-js/package/rule_tester.ts";

import type { Rule } from "../src-js/plugins.ts";

// Wrap `commitBuffer` in a spy, to check whether it's called
vi.mock("../src-js/bindings.js", async (importOriginal) => {
  const bindings = await importOriginal<typeof import("../src-js/bindings.js")>();
  return { ...bindings, commitBuffer: vi.fn(bindings.commitBuffer) };
});

// Rule which flags identifiers named `foo`
const rule: Rule = {
  create(context) {
    return {
      Identifier(node) {
        if (node.name === "foo") context.report({ message: "No foo!", node });
      },
    };
  },
};

it("`RuleTester` handles source text too large for initially committed region of buffer", () => {
  // Collect test cases, and run them all within this test
  const cases: (() => void)[] = [];
  RuleTester.describe = (_name, fn) => fn();
  RuleTester.it = (_name, fn) => {
    cases.push(fn);
  };

  // Source text requires up to 210,000 bytes in buffer (3 bytes per character).
  // On Linux and Windows, that's more than is committed initially (64 KiB or 16 KiB).
  const longCode = "x = 1;\n".repeat(10_000);

  const tester = new RuleTester();
  tester.run("no-foo", rule, {
    valid: [longCode],
    invalid: [
      { code: `${longCode}foo;`, errors: [{ message: "No foo!", line: 10_001, column: 0 }] },
    ],
  });

  expect(cases.length).toBe(2);
  for (const testCase of cases) {
    testCase();
  }

  // `commitBuffer` should be called on Linux and Windows only
  const commitBufferWasCalled = vi.mocked(commitBuffer).mock.calls.length > 0;
  const { platform } = process;
  expect(commitBufferWasCalled).toBe(
    platform === "linux" || platform === "win32" || platform === "android",
  );
});
