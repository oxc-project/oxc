import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, relative } from "node:path";
import { describe, expect, it } from "vite-plus/test";
import { format } from "../../dist/index.js";

describe("format results", () => {
  it.each([["broken.css", "} a { color: red }"]])(
    "should leave %s as-is on an error",
    async (filename, source) => {
      const result = await format(filename, source);
      expect(result.errors).toHaveLength(1);
      expect(result.code).toBe(source);
    },
  );

  it.each([["App.svelte", "svelte", "<script>let   count=$state(0);</script>\n<p>{count}</p>\n"]])(
    "should format %s with `%s: true` as with `{}`",
    async (filename, key, input) => {
      const trueResult = await format(filename, input, { [key]: true });
      const objectResult = await format(filename, input, { [key]: {} });
      expect(trueResult.errors).toStrictEqual([]);
      expect(trueResult.code).toBe(objectResult.code);
    },
  );

  it("should format JSDoc in a .vue `<script>` the same as in plain JS", async () => {
    const jsdoc = `/**
 * @param {string}   name   -  The   name
 * @returns  {boolean}   Whether   it   is   valid
 */
function validate(name) {}`;
    const jsResult = await format("a.js", jsdoc, { jsdoc: {} });
    const vueResult = await format("a.vue", `<script>\n${jsdoc}\n</script>\n`, { jsdoc: {} });
    expect(jsResult.errors).toStrictEqual([]);
    expect(vueResult.errors).toStrictEqual([]);
    expect(vueResult.code).toContain(jsResult.code.trim());
  });

  it.each([
    [{}, `<button onclick="cn('flex content-[&quot;y&quot;]')">Go</button>`],
    [{ jsxSingleQuote: true }, `<button onclick='cn("flex content-[&apos;x&apos;]")'>Go</button>`],
  ])(
    "should keep a Tailwind class list holding a quote unsorted in an HTML attribute (%o)",
    async (options, attribute) => {
      // The host escapes its quote in the code's texts, which a sorted class list is none of
      const result = await format("a.astro", `---\n---\n${attribute}\n`, {
        ...options,
        sortTailwindcss: { functions: ["cn"] },
      });
      expect(result.errors).toStrictEqual([]);
      expect(result.code).toBe(`---\n---\n\n${attribute}\n`);
    },
  );

  it("should resolve a relative Tailwind `config` path from the cwd", async () => {
    const dir = await mkdtemp(join(tmpdir(), "oxfmt-tailwind-"));
    try {
      await writeFile(
        join(dir, "tailwind.config.js"),
        "module.exports = { content: [], theme: { extend: {} }, plugins: [] };",
      );
      const result = await format(
        "src/test.tsx",
        `const A = <div className="p-4 flex">Hello</div>;`,
        {
          sortTailwindcss: { config: join(relative(process.cwd(), dir), "tailwind.config.js") },
        },
      );
      expect(result.errors).toStrictEqual([]);
      expect(result.code).toContain('className="flex p-4"');
    } finally {
      await rm(dir, { recursive: true, force: true });
    }
  });
});
