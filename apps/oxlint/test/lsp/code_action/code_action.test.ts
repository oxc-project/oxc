import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { TextDocument } from "vscode-languageserver-textdocument";
import { describe, expect, it } from "vite-plus/test";
import { createLspConnection, fixFixture, PULL_DIAGNOSTICS_CAPABILITY } from "../utils";

const FIXTURES_DIR = join(import.meta.dirname, "fixtures");

describe("LSP code actions", () => {
  it.each([
    [
      "js",
      "javascript",
      "const x = `line\n raw ${console.log(1)} end`;",
      "// oxlint-disable-next-line no-console\n",
    ],
    [
      "ts",
      "typescript",
      "const x = tag`a\r\n  ${console.log(1)}\r\n`;",
      "// oxlint-disable-next-line no-console\r\n",
    ],
    [
      "tsx",
      "typescriptreact",
      "const x = <div>{`a\n${console.log(1)}`}</div>",
      "// oxlint-disable-next-line no-console\n",
    ],
    [
      "vue",
      "vue",
      "<script setup>const x = `a\n${console.log(1)}`</script>",
      "// oxlint-disable-next-line no-console\n",
    ],
    [
      "js",
      "javascript",
      "const x = `a\nb`; console.log(1);",
      " /* oxlint-disable-line no-console */",
    ],
    [
      "js",
      "javascript",
      'const x = "a\\\nb"; console.log(1);',
      " /* oxlint-disable-line no-console */",
    ],
    ["js", "javascript", "/* a\n b */ console.log(1);", " /* oxlint-disable-line no-console */"],
  ])(
    "disables a line containing multiline text in %s (%s) %s",
    async (ext, language, source, expected) => {
      const text = await applyLineDisable("multiline", ext, language, source);
      expect(text).toBe(expected);
    },
  );

  it("omits the line action between a JSX attribute name and its multiline value", async () => {
    const text = await applyLineDisable(
      "multiline",
      "tsx",
      "typescriptreact",
      'const x = <div title="a\nb" class="x\ny" />;',
    );
    expect(text).toBeUndefined();
  });

  it("keeps template locations for JS plugin diagnostics", async () => {
    const text = await applyLineDisable(
      "js-plugin-fix",
      "js",
      "javascript",
      "const msg = `😀\n${(() => {debugger;})()}`",
    );
    expect(text).toBe("// oxlint-disable-next-line fixes-plugin/fixes\n");
  });

  describe("basic code actions", () => {
    it.each([
      ["fix/test.ts", "typescript"],
      ["suggestion/test.ts", "typescript"],
      ["js-plugin-fix/test.js", "javascript"],
      ["js-plugin-fix/non-zero-offset.js", "javascript"],
      ["js-plugin-suggestion/test.js", "javascript"],
    ])("should handle %s", async (path, languageId) => {
      expect(await fixFixture(FIXTURES_DIR, path, languageId)).toMatchSnapshot();
    });
  });

  describe("code actions hidden behind `fixKind` filter", () => {
    it.each([
      ["suggestion/test.ts", "typescript"],
      ["js-plugin-suggestion/test.js", "javascript"],
    ])("should handle %s", async (path, languageId) => {
      // because these rules are only suggestions, they should be hidden when `fixKind` is set to `safe_fix`. In that case,
      // the only code action valid for this test should be "ignore for this line" and "ignore for this file".
      expect(
        await fixFixture(FIXTURES_DIR, path, languageId, {
          fixKind: "safe_fix",
        }),
      ).toMatchSnapshot();
    });
  });

  describe("with code action only context", () => {
    it.each([
      ["quickfix"],
      ["source.fixAll"],
      ["source.fixAll.oxc"],
      ["source.fixAllDangerous.oxc"],
    ])("should handle %s", async (kind) => {
      expect(
        await fixFixture(
          FIXTURES_DIR,
          "context_only/test.ts",
          "typescript",
          // fix all dangerous needs a dangerous fix kind, otherwise it will return nothing.
          kind === "source.fixAllDangerous.oxc" ? { fixKind: "dangerous_fix" } : undefined,
          {
            diagnostics: [],
            only: [kind],
          },
        ),
      ).toMatchSnapshot();
    });
  });

  describe("rulesCustomization", () => {
    it("should hide rule fix in `source.fixAll.oxc` when rulesCustomization disables this rule", async () => {
      expect(
        await fixFixture(
          FIXTURES_DIR,
          "rules_customization/test.ts",
          "typescript",
          {
            rulesCustomization: {
              "no-debugger": {
                autofix: false,
              },
            },
          },
          {
            diagnostics: [],
            only: ["source.fixAll.oxc"],
          },
        ),
      ).toMatchSnapshot();
    });
  });
});

async function applyLineDisable(fixture: string, ext: string, language: string, source: string) {
  const uri = pathToFileURL(join(FIXTURES_DIR, fixture)).href;
  await using client = createLspConnection();
  await client.initialize([{ name: fixture, uri }], PULL_DIAGNOSTICS_CAPABILITY, [
    { workspaceUri: uri, options: null },
  ]);
  const file = uri + "/element." + ext;
  await client.didOpen(file, language, source);
  const report = await client.diagnostic(file);
  if (report.kind !== "full") throw new Error("Expected a full diagnostic report");
  expect(report.items).toHaveLength(1);
  const actions = await client.codeAction(file, report.items[0].range);
  const action = actions?.find((action) => action.title.endsWith("for this line"));
  expect(actions?.some((action) => action.title.endsWith("for this whole file"))).toBe(true);
  if (!action) return undefined;
  if (!("edit" in action)) throw new Error("Missing disable edit");
  const edits = action.edit?.changes?.[file];
  if (!edits) throw new Error("Expected an edit for this file");
  const doc = TextDocument.create(file, language, 1, source);
  await client.didChange(file, TextDocument.applyEdits(doc, edits));
  expect(await client.diagnostic(file)).toMatchObject({ items: [] });
  return edits[0].newText;
}
