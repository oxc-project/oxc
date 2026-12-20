/**
 * Methods related to globals.
 */

import { debugAssert, debugAssertIsNonNull, typeAssertIs } from "../utils/asserts.ts";

/**
 * Globals for the file being linted.
 * Configured by the user in Oxlint config file.
 */
export type Globals = Record<string, "readonly" | "writable" | "off">;

/**
 * Environments for the file being linted.
 * Configured by the user in Oxlint config file.
 *
 * `false` entries are removed on Rust side before serialization, so values are only ever `true`.
 */
export type Envs = Record<string, true>;

interface ParsedGlobalsAndEnvs {
  readonly globals: Readonly<Globals>;
  readonly envs: Readonly<Envs>;
}

interface CachedGlobalsEntry {
  json: string;
  parsed: ParsedGlobalsAndEnvs | null;
}

const globalsById: (CachedGlobalsEntry | undefined)[] = [];

// Globals and envs for current file.
// `currentConfigId` or `globalsJSON` is set before linting a file, and deserialized lazily on first access.
let currentConfigId = 0;
let globalsJSON: string | null = null;
export let globals: Readonly<Globals> | null = null;
export let envs: Readonly<Envs> | null = null;

/**
 * Updates the globals for the file from a raw JSON string.
 *
 * @param globalsJSONInput - Globals for the file as JSON
 */
export function setGlobalsForFile(globalsJSONInput: string): undefined {
  currentConfigId = 0;
  globalsJSON = globalsJSONInput;
}

/**
 * Updates the globals for the file using an integer config ID assigned by Rust,
 * registering `globalsJSONInput` on first sight of `configId`.
 *
 * @param configId - Integer config ID (`> 0`), or `0` when uncached
 * @param globalsJSONInput - Globals JSON string on first registration, or `null` on cache hit
 */
export function setGlobalsForFileById(
  configId: number,
  globalsJSONInput: string | null,
): undefined {
  currentConfigId = configId;
  if (configId > 0) {
    if (globalsJSONInput !== null) {
      globalsById[configId] = { json: globalsJSONInput, parsed: null };
    }
    globalsJSON = null;
  } else {
    globalsJSON = globalsJSONInput;
  }
}

function parseAndFreezeGlobals(json: string): ParsedGlobalsAndEnvs {
  const parsed: unknown = JSON.parse(json);
  typeAssertIs<ParsedGlobalsAndEnvs>(parsed);
  debugAssert(
    typeof parsed.globals === "object" && parsed.globals !== null && !Array.isArray(parsed.globals),
    "`globals` should be an object",
  );
  debugAssert(
    typeof parsed.envs === "object" && parsed.envs !== null && !Array.isArray(parsed.envs),
    "`envs` should be an object",
  );
  Object.freeze(parsed.globals);
  Object.freeze(parsed.envs);
  return parsed;
}

/**
 * Deserialize globals from JSON, reusing cached frozen objects across files sharing the same config.
 *
 * Caller must ensure that `setGlobalsForFile` or `setGlobalsForFileById` has been called first.
 */
export function initGlobals(): void {
  if (currentConfigId > 0) {
    const entry = globalsById[currentConfigId];
    debugAssertIsNonNull(entry);
    let { parsed } = entry;
    if (parsed === null) {
      parsed = parseAndFreezeGlobals(entry.json);
      entry.parsed = parsed;
      entry.json = "";
    }
    globals = parsed.globals;
    envs = parsed.envs;
    return;
  }

  debugAssertIsNonNull(globalsJSON);
  const parsed = parseAndFreezeGlobals(globalsJSON);
  globals = parsed.globals;
  envs = parsed.envs;
}

/**
 * Reset globals after linting a file.
 */
export function resetGlobals(): undefined {
  globals = null;
  envs = null;
  globalsJSON = null;
  currentConfigId = 0;
}
