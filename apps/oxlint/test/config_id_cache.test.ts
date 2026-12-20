import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { PACKAGE_ROOT_PATH } from "./utils.ts";

let cwd: string;
const cliPath = join(PACKAGE_ROOT_PATH, "dist/cli.js");

beforeEach(() => {
  cwd = mkdtempSync(join(tmpdir(), "oxlint-config-id-cache-"));
});

afterEach(() => {
  rmSync(cwd, { recursive: true, force: true });
});

describe("N-API rule list and config ID cache", () => {
  it("reuses frozen settings and globals objects across files with matching config and isolates nested configs", () => {
    writeFileSync(
      join(cwd, "plugin.mjs"),
      [
        "const seenSettingsByGroup = new Map();",
        "const seenGlobalsByGroup = new Map();",
        "export default {",
        "  meta: { name: 'cfg-cache' },",
        "  rules: {",
        "    checkA: {",
        "      create(ctx) {",
        "        const group = String(ctx.settings.group);",
        "        const prevSettings = seenSettingsByGroup.get(group);",
        "        if (prevSettings !== undefined && prevSettings !== ctx.settings) {",
        "          ctx.report({ loc: { line: 1, column: 0 }, message: 'settings not reused for ' + group });",
        "        }",
        "        seenSettingsByGroup.set(group, ctx.settings);",
        "        const globalsObj = ctx.languageOptions.globals;",
        "        const prevGlobals = seenGlobalsByGroup.get(group);",
        "        if (prevGlobals !== undefined && prevGlobals !== globalsObj) {",
        "          ctx.report({ loc: { line: 1, column: 0 }, message: 'globals not reused for ' + group });",
        "        }",
        "        seenGlobalsByGroup.set(group, globalsObj);",
        "        const gVal = globalsObj[group === 'special' ? 'SPECIAL_GLOBAL' : 'BASE_GLOBAL'];",
        "        return {",
        "          Program(node) {",
        "            ctx.report({ node, message: `A:${group}:${String(gVal)}` });",
        "          },",
        "        };",
        "      },",
        "    },",
        "    checkB: {",
        "      create(ctx) {",
        "        return {",
        "          Program(node) {",
        "            ctx.report({ node, message: `B:${String(ctx.settings.group)}` });",
        "          },",
        "        };",
        "      },",
        "    },",
        "  },",
        "};",
      ].join("\n"),
    );

    writeFileSync(
      join(cwd, ".oxlintrc.json"),
      JSON.stringify({
        ignorePatterns: ["plugin.mjs"],
        categories: { correctness: "off" },
        jsPlugins: ["./plugin.mjs"],
        settings: { group: "base" },
        globals: { BASE_GLOBAL: "readonly" },
        rules: {
          "cfg-cache/checkA": "warn",
        },
      }),
    );

    const subDir = join(cwd, "sub");
    mkdirSync(subDir);
    writeFileSync(
      join(subDir, ".oxlintrc.json"),
      JSON.stringify({
        categories: { correctness: "off" },
        jsPlugins: ["../plugin.mjs"],
        settings: { group: "special" },
        globals: { SPECIAL_GLOBAL: "writable" },
        rules: {
          "cfg-cache/checkA": "warn",
          "cfg-cache/checkB": "warn",
        },
      }),
    );

    for (let i = 0; i < 6; i++) {
      writeFileSync(join(cwd, `base_${i}.js`), `export const x = ${i};\n`);
      writeFileSync(join(subDir, `special_${i}.js`), `export const y = ${i};\n`);
    }

    const res = spawnSync(process.execPath, [cliPath, "--threads=4", "-f", "json", "."], {
      cwd,
      encoding: "utf8",
      timeout: 20_000,
    });
    if (res.error) throw res.error;
    expect({ status: res.status, stderr: res.stderr }).toEqual({ status: 0, stderr: "" });

    const parsed: unknown = JSON.parse(res.stdout);
    if (
      typeof parsed !== "object"
      || parsed === null
      || !("diagnostics" in parsed)
      || !Array.isArray(parsed.diagnostics)
    ) {
      throw new Error(`Unexpected JSON output: ${res.stdout}`);
    }

    const messages: string[] = [];
    for (const item of parsed.diagnostics) {
      if (
        typeof item === "object"
        && item !== null
        && "message" in item
        && typeof item.message === "string"
      ) {
        messages.push(item.message);
      }
    }

    expect(messages.filter((m) => m.includes("not reused"))).toEqual([]);
    expect(messages.filter((m) => m === "A:base:readonly")).toHaveLength(6);
    expect(messages.filter((m) => m === "A:special:writable")).toHaveLength(6);
    expect(messages.filter((m) => m === "B:special")).toHaveLength(6);
    expect(messages).toHaveLength(18);
  });
});
