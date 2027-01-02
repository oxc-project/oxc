import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, it, onTestFinished } from "vite-plus/test";
import { loadViteConfigField } from "../src-js/vite_plus_config.ts";

function createConfigFile(source: string): string {
  const dir = mkdtempSync(join(tmpdir(), "oxc-vite-config-"));
  onTestFinished(() => rmSync(dir, { recursive: true, force: true, maxRetries: 5 }));
  const file = join(dir, "custom.config.mjs");
  writeFileSync(file, source);
  return file;
}

it("returns the field, or null when it is missing", async () => {
  const file = createConfigFile("export default { lint: { rules: {} } };");
  await expect(loadViteConfigField(file, "fmt")).resolves.toBeNull();
  await expect(loadViteConfigField(file, "lint")).resolves.toEqual({ rules: {} });
});

it("does not reuse a previous read after the file changes", async () => {
  const file = createConfigFile("export default { fmt: { semi: false } };");
  await expect(loadViteConfigField(file, "fmt")).resolves.toEqual({ semi: false });

  writeFileSync(file, "export default { fmt: { semi: true } };");
  await expect(loadViteConfigField(file, "fmt")).resolves.toEqual({ semi: true });
});

it.each(["null", "undefined", "[]", "false"])(
  "rejects an explicit lint value of %s",
  async (value) => {
    const file = createConfigFile(`export default { lint: ${value} };`);
    await expect(loadViteConfigField(file, "lint")).rejects.toThrow(
      "The `lint` field in the default export must be an object.",
    );
  },
);
