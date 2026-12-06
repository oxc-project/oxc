import { isObject } from "./utils.ts";

type ToolField = "lint" | "fmt";
type LoadConfigMetadata = (options: {
  configFile: string;
  fields: ToolField[];
}) => Promise<{ config: object } | undefined>;

async function importConfigLoader(): Promise<LoadConfigMetadata> {
  // Only fall back when the installed Vite+ version lacks the subpath.
  // Import failures inside the module must reach the caller.
  let url: string;
  try {
    url = import.meta.resolve("vite-plus/config");
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "ERR_PACKAGE_PATH_NOT_EXPORTED") throw error;
    const { resolveConfigFromFile } = await import("vite-plus");
    return async ({ configFile }) => ({ config: await resolveConfigFromFile(configFile) });
  }
  const { loadConfigMetadata } = await import(url);
  return loadConfigMetadata;
}

// Concurrent requests share the import, not the config. Editors must see file changes.
let loader: Promise<LoadConfigMetadata> | undefined;

/** Read the tool field from the exact config file selected by discovery. */
export async function loadViteConfigField(
  path: string,
  fieldName: ToolField,
): Promise<object | null> {
  loader ??= importConfigLoader();
  return readViteConfigField(path, fieldName, await loader);
}

export async function readViteConfigField(
  path: string,
  fieldName: ToolField,
  loadConfigMetadata: LoadConfigMetadata,
): Promise<object | null> {
  const metadata = await loadConfigMetadata({ configFile: path, fields: [fieldName] });
  // An absent field signals "skip". An explicitly invalid value is an error.
  if (!metadata || !(fieldName in metadata.config)) return null;

  const fieldValue = (metadata.config as Record<string, unknown>)[fieldName];
  if (!isObject(fieldValue)) {
    throw new Error(`The \`${fieldName}\` field in the default export must be an object.`);
  }
  return fieldValue;
}
