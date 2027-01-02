import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { describe, expect, it } from "vite-plus/test";
import { createLspConnection, snapshotShowMessages } from "../utils";
import { WatchKind } from "vscode-languageserver-protocol/node";

describe("LSP initialization", () => {
  it("should start LSP server and respond to initialize request", async () => {
    const dirPath = import.meta.dirname;
    await using client = createLspConnection();
    const initResult = await client.initialize([
      { uri: pathToFileURL(dirPath).href, name: "test" },
    ]);

    expect(initResult.capabilities.documentFormattingProvider).toBe(true);
    expect(initResult.serverInfo?.name).toBe("oxfmt");
  });

  it("should start LSP server without a workspace folder or root uri", async () => {
    await using client = createLspConnection();
    const initResult = await client.initialize(null);

    expect(initResult.capabilities.documentFormattingProvider).toBe(true);
    expect(initResult.serverInfo?.name).toBe("oxfmt");
  });

  it("should append VP version to server info if VP_VERSION env variable is set", async () => {
    const vpVersion = "1.2.3";
    await using client = createLspConnection({
      VP_VERSION: vpVersion,
    });
    const initResult = await client.initialize(null);

    expect(initResult.serverInfo?.version).toContain(`(VP: ${vpVersion})`);
  });

  it("should show a client message when the workspace config is invalid", async () => {
    const dirUri = pathToFileURL(join(import.meta.dirname, "fixtures", "invalid-config")).href;
    await using client = createLspConnection();

    const showMessagePromise = client.getShowMessage();
    await client.initialize([{ uri: dirUri, name: "test" }], {}, [
      { workspaceUri: dirUri, options: null },
    ]);
    const showMessage = await showMessagePromise;
    expect(snapshotShowMessages([showMessage])).toMatchSnapshot();
  });

  it.each([
    [
      undefined,
      [
        "**/.oxfmtrc.json",
        "**/.oxfmtrc.jsonc",
        "**/oxfmt.config.ts",
        "**/oxfmt.config.mts",
        ".editorconfig",
        ".prettierignore",
      ],
    ],
    [
      { "fmt.configPath": "" },
      [
        "**/.oxfmtrc.json",
        "**/.oxfmtrc.jsonc",
        "**/oxfmt.config.ts",
        "**/oxfmt.config.mts",
        ".editorconfig",
        ".prettierignore",
      ],
    ],
    [
      { "fmt.configPath": "./custom-config.json" },
      ["custom-config.json", ".editorconfig", ".prettierignore"],
    ],
    // Vite+ mode: only `vite.config.*`, and nested configs are never discovered
    [
      undefined,
      [
        "vite.config.js",
        "vite.config.mjs",
        "vite.config.ts",
        "vite.config.cjs",
        "vite.config.mts",
        "vite.config.cts",
        ".editorconfig",
        ".prettierignore",
      ],
      { VP_VERSION: "1" },
    ],
  ])(
    "should send correct dynamic watch pattern registration for config: %s",
    async (lspConfig, expectedPatterns, env?: Record<string, string>) => {
      const dirUri = pathToFileURL(import.meta.dirname).href;
      await using client = createLspConnection(env);
      await client.initialize(
        [{ uri: dirUri, name: "test" }],
        {
          workspace: {
            didChangeWatchedFiles: {
              dynamicRegistration: true,
            },
          },
        },
        [{ workspaceUri: dirUri, options: lspConfig }],
      );
      const registrations = await client.getDynamicRegistration();
      expect(registrations).toEqual([
        {
          id: `watcher-${dirUri}`,
          method: "workspace/didChangeWatchedFiles",
          registerOptions: {
            watchers: expectedPatterns.map((pattern) => ({
              globPattern: {
                baseUri: dirUri,
                pattern,
              },
              kind: WatchKind.Create | WatchKind.Change | WatchKind.Delete,
            })),
          },
        },
      ]);
    },
  );
});
