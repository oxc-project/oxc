import { isObject } from "./utils.ts";

type StaticConfigReader = (
  path: string,
  fieldName: "lint" | "fmt",
) => { value: unknown } | undefined;

async function loadStaticConfigReader(): Promise<StaticConfigReader | undefined> {
  // Older Vite+ peers do not export this optional entry. Resolve it separately
  // so errors inside an installed reader still reach the caller.
  let url: string;
  try {
    url = import.meta.resolve("vite-plus/static-config");
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ERR_PACKAGE_PATH_NOT_EXPORTED") return;
    throw error;
  }
  const { readStaticConfigField } = await import(url);
  return readStaticConfigField;
}

// Share in-flight imports across concurrent callers, but read the file again
// on every request so editor reloads observe changes.
let staticReader: Promise<StaticConfigReader | undefined> | undefined;
let vitePlusCache: Promise<typeof import("vite-plus")> | undefined;

/**
 * Read a Vite+ tool field from the exact config file selected by discovery.
 * Dynamic configs use Vite's resolver so plugin hooks see a config-relative root
 * even when the LSP's cwd is another folder of a multi-root workspace.
 *
 * @returns The field as an object, or `null` when the field is missing (signals "skip")
 * @throws When the field exists but is not a plain object
 */
export async function loadViteConfigField(
  path: string,
  fieldName: "lint" | "fmt",
): Promise<object | null> {
  staticReader ??= loadStaticConfigReader();
  return readViteConfigField(path, fieldName, await staticReader);
}

export async function readViteConfigField(
  path: string,
  fieldName: "lint" | "fmt",
  readStaticConfigField: StaticConfigReader | undefined,
): Promise<object | null> {
  const result = readStaticConfigField?.(path, fieldName);
  let fieldValue: unknown;
  if (result !== undefined) {
    if (result.value === undefined) return null;
    fieldValue = result.value;
  } else {
    vitePlusCache ??= import("vite-plus");
    const { resolveConfigFromFile } = await vitePlusCache;
    const config = (await resolveConfigFromFile(path)) as unknown as Record<string, unknown>;
    if (!(fieldName in config)) return null;
    fieldValue = config[fieldName];
  }

  if (!isObject(fieldValue)) {
    throw new Error(`The \`${fieldName}\` field in the default export must be an object.`);
  }
  return fieldValue;
}
