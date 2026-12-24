/*
 * Methods related to globals.
 */

import { debugAssert, debugAssertIsNonNull, typeAssertIs } from "../utils/asserts.ts";

/**
 * Globals for the file being linted.
 *
 * Globals are deserialized from JSON, so can only contain JSON-compatible values.
 * Each global variable maps to "readonly", "writable", or "off".
 */
export type Globals = Record<string, "readonly" | "writable" | "off">;

/**
 * Environments for the file being linted.
 *
 * Only includes environments that are enabled, so all properties are `true`.
 */
export type Envs = Record<string, true>;

/**
 * Frozen parsed globals and environments pair cached by raw JSON string.
 */
export interface ParsedGlobalsAndEnvs {
  readonly globals: Readonly<Globals>;
  readonly envs: Readonly<Envs>;
}

const MAX_CACHED_GLOBALS_CONFIGS = 64;
const globalsConfigCache = new Map<string, ParsedGlobalsAndEnvs>();
let lastGlobalsJSON: string | null = null;
let lastGlobalsConfig: ParsedGlobalsAndEnvs | null = null;

// Globals and envs for current file.
// `globalsJSON` is set before linting a file by `setGlobalsForFile`.
// `globals` and `envs` are deserialized from `globalsJSON` lazily upon first access.
let globalsJSON: string | null = null;
export let globals: Readonly<Globals> | null = null;
export let envs: Readonly<Envs> | null = null;
export let currentGlobalsConfig: ParsedGlobalsAndEnvs | null = null;

/**
 * Updates the globals for the file.
 *
 * @param globalsJSONInput - Globals for the file as JSON
 */
export function setGlobalsForFile(globalsJSONInput: string): undefined {
  globalsJSON = globalsJSONInput;
}

/**
 * Deserialize globals from JSON, reusing cached frozen objects when `globalsJSON` is unchanged.
 *
 * Caller must ensure that `globalsJSON` has been initialized before calling this function.
 */
export function initGlobals(): void {
  debugAssertIsNonNull(globalsJSON);

  if (globalsJSON === lastGlobalsJSON && lastGlobalsConfig !== null) {
    currentGlobalsConfig = lastGlobalsConfig;
    globals = lastGlobalsConfig.globals;
    envs = lastGlobalsConfig.envs;
    return;
  }

  let cached = globalsConfigCache.get(globalsJSON);
  if (cached === undefined) {
    const parsed: unknown = JSON.parse(globalsJSON);
    typeAssertIs<ParsedGlobalsAndEnvs>(parsed);

    debugAssert(
      typeof parsed.globals === "object"
        && parsed.globals !== null
        && !Array.isArray(parsed.globals),
      "`globals` should be an object",
    );
    debugAssert(
      typeof parsed.envs === "object" && parsed.envs !== null && !Array.isArray(parsed.envs),
      "`envs` should be an object",
    );

    Object.freeze(parsed.globals);
    Object.freeze(parsed.envs);

    cached = { globals: parsed.globals, envs: parsed.envs };
    if (globalsConfigCache.size >= MAX_CACHED_GLOBALS_CONFIGS) {
      const oldestKey = globalsConfigCache.keys().next().value;
      if (oldestKey !== undefined) globalsConfigCache.delete(oldestKey);
    }
    globalsConfigCache.set(globalsJSON, cached);
  }

  lastGlobalsJSON = globalsJSON;
  lastGlobalsConfig = cached;
  currentGlobalsConfig = cached;
  globals = cached.globals;
  envs = cached.envs;
}

/**
 * Reset globals.
 */
export function resetGlobals(): undefined {
  globals = null;
  envs = null;
  globalsJSON = null;
  currentGlobalsConfig = null;
}
