/**
 * Settings for the file being linted.
 */

import { deepFreezeJsonValue } from "./json.ts";
import { debugAssertIsNonNull, typeAssertIs } from "../utils/asserts.ts";

import type { JsonObject } from "./json.ts";

/**
 * Settings for the file being linted.
 * Configured by the user in Oxlint config file.
 * Shared across all rules/plugins, and immutable.
 */
export type Settings = JsonObject;

interface CachedSettingsEntry {
  json: string;
  parsed: Readonly<Settings> | null;
}

const settingsById: (CachedSettingsEntry | undefined)[] = [];

// Settings for current file.
// `currentConfigId` or `settingsJSON` is set before linting a file, and deserialized lazily on first access.
let currentConfigId = 0;
let settingsJSON: string | null = null;
export let settings: Readonly<Settings> | null = null;

/**
 * Updates the settings for the file from a raw JSON string.
 *
 * @param settingsJSONInput - Settings for the file as JSON
 */
export function setSettingsForFile(settingsJSONInput: string): undefined {
  currentConfigId = 0;
  settingsJSON = settingsJSONInput;
}

/**
 * Updates the settings for the file using an integer config ID assigned by Rust,
 * registering `settingsJSONInput` on first sight of `configId`.
 *
 * @param configId - Integer config ID (`> 0`), or `0` when uncached
 * @param settingsJSONInput - Settings JSON string on first registration, or `null` on cache hit
 */
export function setSettingsForFileById(
  configId: number,
  settingsJSONInput: string | null,
): undefined {
  currentConfigId = configId;
  if (configId > 0) {
    if (settingsJSONInput !== null) {
      settingsById[configId] = { json: settingsJSONInput, parsed: null };
    }
    settingsJSON = null;
  } else {
    settingsJSON = settingsJSONInput;
  }
}

function parseAndFreezeSettings(json: string): Readonly<Settings> {
  const parsed: unknown = JSON.parse(json);
  typeAssertIs<Settings>(parsed);
  deepFreezeJsonValue(parsed);
  return parsed;
}

/**
 * Deserialize settings from JSON, reusing cached frozen objects across files sharing the same config.
 */
export function initSettings(): undefined {
  if (currentConfigId > 0) {
    const entry = settingsById[currentConfigId];
    debugAssertIsNonNull(entry);
    let { parsed } = entry;
    if (parsed === null) {
      parsed = parseAndFreezeSettings(entry.json);
      entry.parsed = parsed;
      entry.json = "";
    }
    settings = parsed;
    return;
  }

  debugAssertIsNonNull(settingsJSON);
  settings = parseAndFreezeSettings(settingsJSON);
}

/**
 * Reset settings after linting a file.
 */
export function resetSettings(): undefined {
  settings = null;
  settingsJSON = null;
  currentConfigId = 0;
}
