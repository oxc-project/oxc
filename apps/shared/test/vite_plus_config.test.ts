import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, it, vi } from "vitest";
import { loadViteConfigField, readViteConfigField } from "../src-js/vite_plus_config.ts";

it("reads the selected file on every request without resolving Vite", async () => {
  // No file exists, so an unintended fallback to Vite would fail.
  const path = "/project/custom.config.ts";
  const read = vi
    .fn()
    .mockReturnValueOnce({ value: { semi: false } })
    .mockReturnValueOnce({ value: undefined });

  await expect(readViteConfigField(path, "fmt", read)).resolves.toEqual({ semi: false });
  await expect(readViteConfigField(path, "fmt", read)).resolves.toBeNull();
  expect(read).toHaveBeenCalledWith(path, "fmt");
});

it("resolves dynamic fields through Vite, including fields added by plugins", async ({
  onTestFinished,
}) => {
  const dir = mkdtempSync(join(tmpdir(), "oxc-vite-config-"));
  onTestFinished(() => rmSync(dir, { recursive: true, force: true, maxRetries: 5 }));
  const path = join(dir, "custom.config.mjs");
  writeFileSync(
    path,
    `export default () => ({
    plugins: [{ name: "add-lint", config: () => ({ lint: { rules: {} } }) }],
  });`,
  );

  await expect(loadViteConfigField(path, "lint")).resolves.toEqual({ rules: {} });
  await expect(readViteConfigField(path, "fmt", () => undefined)).resolves.toBeNull();
  // Older peers have no static reader.
  await expect(readViteConfigField(path, "lint", undefined)).resolves.toEqual({ rules: {} });
});

it("rejects an explicit null instead of treating the field as missing", async () => {
  await expect(
    readViteConfigField("/project/vite.config.ts", "lint", () => ({ value: null })),
  ).rejects.toThrow("The `lint` field in the default export must be an object.");
});

it("propagates reader failures without retrying through Vite", async () => {
  const read = () => {
    throw new Error("reader failed");
  };

  await expect(readViteConfigField("/project/vite.config.ts", "fmt", read)).rejects.toThrow(
    "reader failed",
  );
});
