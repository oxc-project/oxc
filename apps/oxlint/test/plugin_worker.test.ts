import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { PACKAGE_ROOT_PATH } from "./utils.ts";

let cwd: string;
const cliPath = join(PACKAGE_ROOT_PATH, "dist/cli.js");

beforeEach(() => {
  cwd = mkdtempSync(join(tmpdir(), "oxlint-plugin-worker-"));
  writeFileSync(
    join(cwd, ".oxlintrc.json"),
    JSON.stringify({
      ignorePatterns: ["plugin.mjs", "valid-plugin.mjs"],
      categories: { correctness: "off" },
      jsPlugins: [{ name: "test-worker", specifier: "./plugin.mjs" }],
      settings: { tagPrefix: "root" },
      rules: { "test-worker/check": ["error", "replacement"] },
    }),
  );
  for (let i = 0; i < 64; i++) {
    writeFileSync(join(cwd, `${i}.js`), 'export const old = "日本語";\n');
  }
});

afterEach(() => {
  rmSync(cwd, { recursive: true, force: true });
});

function runPool(workers: number, pluginCode: string, ...extraArgs: string[]) {
  writeFileSync(
    join(cwd, "plugin.mjs"),
    'import { isMainThread, threadId, workerData } from "node:worker_threads";\nimport { appendFileSync } from "node:fs";\n'
      + pluginCode,
  );
  const result = spawnSync(process.execPath, [cliPath, `--js-threads=${workers}`, ...extraArgs], {
    cwd,
    encoding: "utf8",
    timeout: 20_000,
    killSignal: "SIGKILL",
  });
  if (result.error) throw result.error;
  return result;
}

const fixPlugin = [
  "export default {",
  "  rules: {",
  "    check: {",
  "      meta: { fixable: 'code', schema: [{ type: 'string' }] },",
  "      create(ctx) {",
  "        const tag = isMainThread ? 'main' : ('t:' + threadId);",
  "        appendFileSync('seen.txt', tag + ':' + String(ctx.settings.tagPrefix) + '\\n');",
  "        return {",
  "          \"VariableDeclarator > Identifier[name='old']\"(node) {",
  "            ctx.report({",
  "              node,",
  "              message: 'rename',",
  "              fix: (f) => f.replaceText(node, ctx.options[0]),",
  "            });",
  "          },",
  "        };",
  "      },",
  "    },",
  "  },",
  "};",
].join("\n");

describe("JS plugin worker_threads pool", () => {
  it("distributes files across multiple worker_threads with UTF-16 fixes, rule options, and nested settings", () => {
    const subDir = join(cwd, "nested");
    mkdirSync(subDir);
    writeFileSync(
      join(subDir, ".oxlintrc.json"),
      JSON.stringify({
        categories: { correctness: "off" },
        jsPlugins: [{ name: "test-worker", specifier: "../plugin.mjs" }],
        settings: { tagPrefix: "nested" },
        rules: { "test-worker/check": ["error", "nestedReplacement"] },
      }),
    );
    for (let i = 0; i < 16; i++) {
      writeFileSync(join(subDir, `${i}.js`), 'export const old = "日本語";\n');
    }

    const result = runPool(4, fixPlugin, "--threads=4", "--fix", ".");
    expect({ status: result.status, stderr: result.stderr }).toEqual({ status: 0, stderr: "" });
    expect(result.stdout).toContain("using 4 threads");

    const lines = readFileSync(join(cwd, "seen.txt"), "utf8").trim().split("\n").filter(Boolean);
    expect(lines).toHaveLength(80);
    const uniqueWorkers = new Set(lines.map((l) => l.slice(0, l.lastIndexOf(":"))));
    expect(uniqueWorkers.size).toBeGreaterThanOrEqual(2);
    expect(lines.filter((l) => l.endsWith(":root"))).toHaveLength(64);
    expect(lines.filter((l) => l.endsWith(":nested"))).toHaveLength(16);

    for (let i = 0; i < 64; i++) {
      expect(readFileSync(join(cwd, `${i}.js`), "utf8")).toBe(
        'export const replacement = "日本語";\n',
      );
    }
    for (let i = 0; i < 16; i++) {
      expect(readFileSync(join(subDir, `${i}.js`), "utf8")).toBe(
        'export const nestedReplacement = "日本語";\n',
      );
    }
  });

  it("preserves explicit --threads count when --js-threads exceeds --threads", () => {
    const result = runPool(4, fixPlugin, "--threads=2", "--fix", ".");
    expect({ status: result.status, stderr: result.stderr }).toEqual({ status: 0, stderr: "" });
    expect(result.stdout).toContain("using 2 threads");
  });

  it("bypasses worker pool when --threads=1 is passed", () => {
    const guardPlugin = `if (!isMainThread) process.exit(9);\n${fixPlugin}`;
    const result = runPool(4, guardPlugin, "--fix", "--threads=1", ".");
    expect({ status: result.status, stderr: result.stderr }).toEqual({ status: 0, stderr: "" });
  });

  it("succeeds without spawning workers when no jsPlugins are configured", () => {
    writeFileSync(
      join(cwd, ".oxlintrc.json"),
      JSON.stringify({ categories: { correctness: "off" } }),
    );
    const result = spawnSync(process.execPath, [cliPath, "--js-threads=4", "."], {
      cwd,
      encoding: "utf8",
      timeout: 20_000,
    });
    if (result.error) throw result.error;
    expect({ status: result.status, stderr: result.stderr }).toEqual({ status: 0, stderr: "" });
  });

  it("rejects inconsistent plugin rule registration across workers and nested configs without panicking", () => {
    writeFileSync(join(cwd, "valid-plugin.mjs"), fixPlugin);
    const subDir = join(cwd, "sub2");
    mkdirSync(subDir);
    writeFileSync(
      join(subDir, ".oxlintrc.json"),
      JSON.stringify({
        categories: { correctness: "off" },
        jsPlugins: [{ name: "valid-worker", specifier: "../valid-plugin.mjs" }],
        rules: { "valid-worker/check": ["error", "ok"] },
      }),
    );
    writeFileSync(join(subDir, "a.js"), 'export const old = "日本語";\n');

    const inconsistent = fixPlugin.replace("check:", "[isMainThread ? 'check' : 'other']:");
    const result = runPool(4, inconsistent, ".");
    expect(result.status).toBe(1);
    expect(result.signal).toBeNull();
    expect(result.stdout + result.stderr).toContain("Inconsistent JS plugin registration");
  });

  it("fails cleanly without hanging when a worker exits during plugin load across nested configs", () => {
    writeFileSync(join(cwd, "valid-plugin.mjs"), fixPlugin);
    const subDir = join(cwd, "sub2");
    mkdirSync(subDir);
    writeFileSync(
      join(subDir, ".oxlintrc.json"),
      JSON.stringify({
        categories: { correctness: "off" },
        jsPlugins: [{ name: "valid-worker", specifier: "../valid-plugin.mjs" }],
        rules: { "valid-worker/check": ["error", "ok"] },
      }),
    );
    writeFileSync(join(subDir, "a.js"), 'export const old = "日本語";\n');

    const crashOnImport = `if (!isMainThread) process.exit(7);\n${fixPlugin}`;
    const result = runPool(4, crashOnImport, ".");
    expect(result.status).toBe(1);
    expect(result.signal).toBeNull();
    expect(result.stdout + result.stderr).toContain("exited unexpectedly with code 7");
  });

  it("fails cleanly without hanging when one worker exits synchronously or asynchronously while sibling workers walk ASTs", () => {
    const syncCrashMidLint = [
      "export default {",
      "  rules: {",
      "    check: {",
      "      meta: { schema: [{ type: 'string' }] },",
      "      create(ctx) {",
      "        if (!isMainThread && workerData?.workerIndex === 1) {",
      "          appendFileSync('sync-crash.txt', 'hit\\n');",
      "          process.exit(5);",
      "        }",
      "        return {",
      "          Identifier(node) {",
      "            ctx.sourceCode.getTokens(node);",
      "            ctx.sourceCode.getAllComments();",
      "          },",
      "        };",
      "      },",
      "    },",
      "  },",
      "};",
    ].join("\n");
    const syncResult = runPool(4, syncCrashMidLint, "--threads=8", ".");
    expect(syncResult.status).not.toBe(0);
    expect(syncResult.signal).toBeNull();
    expect(readFileSync(join(cwd, "sync-crash.txt"), "utf8")).toContain("hit");

    const asyncCrashMidLint = [
      "export default {",
      "  rules: {",
      "    check: {",
      "      meta: { schema: [{ type: 'string' }] },",
      "      create(ctx) {",
      "        if (!isMainThread && workerData?.workerIndex === 1) {",
      "          appendFileSync('async-crash.txt', 'hit\\n');",
      "          setImmediate(() => {",
      "            throw new Error('async worker boom');",
      "          });",
      "        }",
      "        return {",
      "          Identifier(node) {",
      "            ctx.sourceCode.getTokens(node);",
      "            ctx.sourceCode.getAllComments();",
      "          },",
      "        };",
      "      },",
      "    },",
      "  },",
      "};",
    ].join("\n");
    const asyncResult = runPool(4, asyncCrashMidLint, "--threads=8", ".");
    expect(asyncResult.status).not.toBe(0);
    expect(asyncResult.signal).toBeNull();
    expect(readFileSync(join(cwd, "async-crash.txt"), "utf8")).toContain("hit");
    expect(asyncResult.stderr).toContain("async worker boom");
  });

  it("recovers live worker tokens without hanging when a synchronous JS exception escapes lintFile", () => {
    const freezeLinesPlugin = [
      "export default {",
      "  rules: {",
      "    check: {",
      "      meta: { schema: [{ type: 'string' }] },",
      "      create(ctx) {",
      "        Object.freeze(ctx.sourceCode.lines);",
      "        return {};",
      "      },",
      "    },",
      "  },",
      "};",
    ].join("\n");
    const result = runPool(4, freezeLinesPlugin, "--threads=8", ".");
    expect(result.status).toBe(1);
    expect(result.signal).toBeNull();
    expect(result.stdout + result.stderr).toContain("`lintFile` threw an error");
  });
});
