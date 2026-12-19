import { beforeEach, describe, expect, it, vi } from "vitest";

const importJsConfigMock = vi.fn<(path: string, cacheKey: number) => Promise<object>>();
const loadViteConfigFieldMock =
  vi.fn<(path: string, field: "lint" | "fmt") => Promise<object | null>>();

vi.mock("@oxapps/shared", () => ({
  importJsConfig: importJsConfigMock,
  loadViteConfigField: loadViteConfigFieldMock,
}));

const { loadJsConfigs, loadVitePlusConfigs } = await import("../src-js/js_config.ts");

function getFailures(json: string): { path: string; error: string }[] {
  const parsed = JSON.parse(json) as { Failures: { path: string; error: string }[] };
  return parsed.Failures.map(({ path, error }) => ({
    path,
    error: error.split("\n")[0],
  }));
}

describe("js_config Promise validation", () => {
  beforeEach(() => {
    importJsConfigMock.mockReset();
    loadViteConfigFieldMock.mockReset();
  });

  it("rejects a top-level Promise field", async () => {
    importJsConfigMock.mockResolvedValue({
      rules: Promise.resolve({ "no-debugger": "error" }),
    });

    expect(getFailures(await loadJsConfigs(["/oxlint.config.ts"]))).toEqual([
      {
        path: "/oxlint.config.ts",
        error: "Error: `rules` must not be a Promise (`await` it first).",
      },
    ]);
  });

  it("rejects a Promise value for extends and extends entries", async () => {
    importJsConfigMock
      .mockResolvedValueOnce({ extends: Promise.resolve([{ rules: {} }]) })
      .mockResolvedValueOnce({ extends: [Promise.resolve({ rules: {} })] })
      .mockResolvedValueOnce({ extends: [{ extends: Promise.resolve([]) }] });

    expect(
      getFailures(await loadJsConfigs(["/a.config.ts", "/b.config.ts", "/c.config.ts"])),
    ).toEqual([
      {
        path: "/a.config.ts",
        error: "Error: `extends` must not be a Promise (`await` it first).",
      },
      {
        path: "/b.config.ts",
        error: "Error: `extends[0]` must not be a Promise (`await` it first).",
      },
      {
        path: "/c.config.ts",
        error: "Error: `extends[0].extends` must not be a Promise (`await` it first).",
      },
    ]);
  });

  it("rejects Promises nested inside arrays and objects", async () => {
    importJsConfigMock
      .mockResolvedValueOnce({
        overrides: [{ files: ["*.ts"], rules: { "no-debugger": Promise.resolve("error") } }],
      })
      .mockResolvedValueOnce({
        rules: { "no-console": ["error", Promise.resolve({ allow: ["warn"] })] },
      });

    expect(
      getFailures(await loadJsConfigs(["/overrides.config.ts", "/options.config.ts"])),
    ).toEqual([
      {
        path: "/overrides.config.ts",
        error: "Error: `overrides[0].rules.no-debugger` must not be a Promise (`await` it first).",
      },
      {
        path: "/options.config.ts",
        error: "Error: `rules.no-console[1]` must not be a Promise (`await` it first).",
      },
    ]);
  });

  it("rejects object and callable thenables", async () => {
    // oxlint-disable-next-line unicorn/no-thenable
    const callableThenable = Object.assign(() => {}, { then: () => {} });
    importJsConfigMock
      // oxlint-disable-next-line unicorn/no-thenable
      .mockResolvedValueOnce({ rules: { then: () => {} } })
      .mockResolvedValueOnce({ settings: { custom: callableThenable } });

    expect(getFailures(await loadJsConfigs(["/obj.config.ts", "/fn.config.ts"]))).toEqual([
      {
        path: "/obj.config.ts",
        error: "Error: `rules` must not be a Promise (`await` it first).",
      },
      {
        path: "/fn.config.ts",
        error: "Error: `settings.custom` must not be a Promise (`await` it first).",
      },
    ]);
  });

  it("does not re-walk root on self-reference before reporting the root field path", async () => {
    const config: Record<string, unknown> = {};
    config.self = config;
    config.rules = Promise.resolve({});
    importJsConfigMock.mockResolvedValue(config);

    expect(getFailures(await loadJsConfigs(["/self.config.ts"]))).toEqual([
      {
        path: "/self.config.ts",
        error: "Error: `rules` must not be a Promise (`await` it first).",
      },
    ]);
  });

  it("validates Vite+ lint config fields and preserves null skips", async () => {
    loadViteConfigFieldMock
      .mockResolvedValueOnce({ rules: Promise.resolve({}) })
      .mockResolvedValueOnce(null);

    expect(getFailures(await loadVitePlusConfigs(["/vite.config.ts"]))).toEqual([
      {
        path: "/vite.config.ts",
        error: "Error: `rules` must not be a Promise (`await` it first).",
      },
    ]);

    const skipped = JSON.parse(await loadVitePlusConfigs(["/vite.config.ts"]));
    expect(skipped).toEqual({ Success: [{ path: "/vite.config.ts", config: null }] });
  });

  it("allows valid configs with shared object references", async () => {
    const shared = { "no-debugger": "error" };
    importJsConfigMock.mockResolvedValue({
      rules: shared,
      overrides: [{ files: ["*.ts"], rules: shared }],
    });

    const result = JSON.parse(await loadJsConfigs(["/valid.config.ts"]));
    expect(result).toEqual({
      Success: [
        {
          path: "/valid.config.ts",
          config: {
            rules: shared,
            overrides: [{ files: ["*.ts"], rules: shared }],
          },
        },
      ],
    });
  });
});
