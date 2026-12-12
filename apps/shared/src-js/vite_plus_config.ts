import { isObject } from "./utils.ts";

// Share the import across concurrent requests. Editors need a fresh config on each read.
let configModule: Promise<typeof import("vite-plus/config")> | undefined;

/** Read the declared tool field from the exact config file selected by discovery. */
export async function loadViteConfigField(
  configFile: string,
  field: "lint" | "fmt",
): Promise<object | null> {
  configModule ??= import("vite-plus/config");
  const { loadUserConfig } = await configModule;
  const loaded = await loadUserConfig({ configFile, fields: [field] });

  // Skip missing fields, but reject an explicit `undefined`.
  if (!loaded || !(field in loaded.config)) return null;

  const value = loaded.config[field];
  if (!isObject(value)) {
    throw new Error(`The \`${field}\` field in the default export must be an object.`);
  }
  return value;
}
