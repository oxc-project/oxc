import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { expect, it, onTestFinished, vi } from "vitest";
import { loadViteConfigField, readViteConfigField } from "../src-js/vite_plus_config.ts";

const path = "/project/custom.config.ts";

it("requests only the selected field and reads it again on reload", async () => {
  const load = vi
    .fn()
    .mockResolvedValueOnce({ path, config: { fmt: { semi: false } } })
    .mockResolvedValueOnce({ path, config: {} })
    .mockResolvedValueOnce(undefined);

  await expect(readViteConfigField(path, "fmt", load)).resolves.toEqual({ semi: false });
  await expect(readViteConfigField(path, "fmt", load)).resolves.toBeNull();
  await expect(readViteConfigField(path, "lint", load)).resolves.toBeNull();
  expect(load.mock.calls).toEqual([
    [{ configFile: path, fields: ["fmt"] }],
    [{ configFile: path, fields: ["fmt"] }],
    [{ configFile: path, fields: ["lint"] }],
  ]);
});

it.each([{ lint: null }, { lint: undefined }, { lint: [] }, { lint: false }])(
  "rejects an explicit invalid field (%j)",
  async ({ lint }) => {
    const load = async () => ({ path, config: { lint } });
    await expect(readViteConfigField(path, "lint", load)).rejects.toThrow(
      "The `lint` field in the default export must be an object.",
    );
  },
);

it("propagates metadata errors without retrying through Vite", async () => {
  const error = Object.assign(new Error("failed import"), {
    code: "ERR_PACKAGE_PATH_NOT_EXPORTED",
  });
  const load = vi.fn().mockRejectedValue(error);
  await expect(readViteConfigField(path, "fmt", load)).rejects.toBe(error);
  expect(load).toHaveBeenCalledTimes(1);
});

function createConfigFile(source: string): string {
  const dir = mkdtempSync(join(tmpdir(), "oxc-vite-config-"));
  onTestFinished(() => rmSync(dir, { recursive: true, force: true, maxRetries: 5 }));
  const file = join(dir, "custom.config.mjs");
  writeFileSync(join(dir, "vite.config.mjs"), "export default { fmt: { semi: true } };");
  writeFileSync(file, source);
  return file;
}

it("loads the selected file with the installed Vite+ peer", async () => {
  const file = createConfigFile("export default () => ({ fmt: { semi: false } });");

  await expect(loadViteConfigField(file, "fmt")).resolves.toEqual({ semi: false });
  await expect(loadViteConfigField(file, "lint")).resolves.toBeNull();
  await expect(loadViteConfigField(join(dirname(file), "missing.mjs"), "fmt")).rejects.toThrow(
    "missing.mjs",
  );
});

it("reads declared fields on metadata-aware peers and keeps legacy plugin behavior otherwise", async () => {
  let hasMetadata = true;
  try {
    import.meta.resolve("vite-plus/config");
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "ERR_PACKAGE_PATH_NOT_EXPORTED") throw error;
    hasMetadata = false;
  }

  const file = createConfigFile(`export default () => ({
    fmt: { semi: false },
    plugins: [{
      name: "modify-tool-settings",
      config(config) {
        config.fmt.semi = true;
        return { lint: { rules: { "no-console": "error" } } };
      },
    }],
  });`);

  await expect(loadViteConfigField(file, "fmt")).resolves.toEqual({ semi: !hasMetadata });
  await expect(loadViteConfigField(file, "lint")).resolves.toEqual(
    hasMetadata ? null : { rules: { "no-console": "error" } },
  );
});
