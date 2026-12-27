// Test `rawTransferSupported()` respects the process's maximum address space.
//
// Raw transfer buffers reserve a large chunk of address space, which counts against a finite
// `RLIMIT_AS` (`ulimit -v`). Under such a limit, `rawTransferSupported()` must return `false`,
// so callers which gate `rawTransfer` on it fall back to parsing without raw transfer,
// instead of getting `Error: Failed to allocate raw transfer buffer`.
// Ref: https://github.com/oxc-project/oxc/issues/32354

import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

// `ulimit -v` is a Linux shell builtin. RLIMIT_AS exists on other Unix systems,
// but only Linux is known to have CI environments with a finite limit.
const isLinux = process.platform === "linux";

const GIB_IN_KIB = 1024 * 1024;

const parserEntryPath = fileURLToPath(new URL("../src-js/index.js", import.meta.url));

// Script for a child Node process: print `rawTransferSupported()`, then parse a file,
// using raw transfer only if it's reported as supported.
const childScript =
  "import(process.env.OXC_PARSER_ENTRY).then((m) => {"
  + "const supported = m.rawTransferSupported();"
  + 'console.log("supported: " + supported);'
  + 'const result = m.parseSync("a.ts", "export const x = 1", { rawTransfer: supported });'
  + 'console.log("parse ok, body len: " + result.program.body.length);'
  + "});";

/**
 * Run the child script in a Node process whose `RLIMIT_AS` is set to `kib` KiB.
 *
 * @param kib - `RLIMIT_AS` for the child process, in KiB
 * @returns Lines printed by the child process
 */
function runChildUnderAddressSpaceLimit(kib: number): string[] {
  const output = execFileSync("sh", ["-c", `ulimit -v ${kib} && exec node -e '${childScript}'`], {
    env: { ...process.env, OXC_PARSER_ENTRY: parserEntryPath },
    encoding: "utf8",
    timeout: 30_000,
  });
  return output.trim().split("\n");
}

describe("rawTransferSupported", () => {
  it.skipIf(!isLinux)(
    "returns `false` under `RLIMIT_AS` below the 16 GiB threshold, so callers fall back",
    () => {
      // 6 GiB: the raw transfer buffer's reservation alone is 6 GiB, so allocation is
      // certain to fail. Parsing must still work, without raw transfer.
      expect(runChildUnderAddressSpaceLimit(6 * GIB_IN_KIB)).toEqual([
        "supported: false",
        "parse ok, body len: 1",
      ]);
    },
  );

  it.skipIf(!isLinux)("returns `true` under `RLIMIT_AS` at or above the threshold", () => {
    // 16 GiB: enough headroom for the reservation plus the rest of the process.
    // Raw transfer is used, and works.
    expect(runChildUnderAddressSpaceLimit(16 * GIB_IN_KIB)).toEqual([
      "supported: true",
      "parse ok, body len: 1",
    ]);
  });
});
