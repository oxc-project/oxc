import { walkProgramWithCfg, resetCfgWalk } from "./cfg.ts";
import { setupFileContext, resetFileContext } from "./context.ts";
import { registeredRules } from "./load.ts";
import { allOptions, DEFAULT_OPTIONS_ID } from "./options.ts";
import { diagnostics } from "./report.ts";
import { setSettingsForFile, resetSettings } from "./settings.ts";
import {
  ast,
  ensureFullAst,
  initAstShell,
  resetSourceAndAst,
  setupSourceForFile,
} from "./source_code.ts";
import visitorKeys from "../generated/keys.ts";
import { NODE_TYPE_IDS_MAP } from "../generated/type_ids.ts";
import {
  BUFFER_SIZE,
  HAS_BOM_FLAG_POS,
  HAS_NODE_MASK_FLAG_POS,
  NODE_MASK_0_POS_32,
  NODE_MASK_1_POS_32,
  NODE_MASK_2_POS_32,
  NODE_MASK_3_POS_32,
  NODE_MASK_4_POS_32,
  NODE_MASK_5_POS_32,
} from "../generated/constants.ts";
import { debugAssert, debugAssertIsNonNull } from "../utils/asserts.ts";
import { getErrorMessage } from "../utils/utils.ts";
import { setGlobalsForFile, resetGlobals } from "./globals.ts";
import { resetWeakMaps } from "./weak_map.ts";
import { switchWorkspace } from "./workspace.ts";
import { timeCall, wrapTimedFunction } from "./timing.ts";
import {
  activeVisitorMask0,
  activeVisitorMask1,
  activeVisitorMask2,
  activeVisitorMask3,
  activeVisitorMask4,
  activeVisitorMask5,
  compiledVisitor,
  finalizeCompiledVisitor,
  recordRuleVisitor,
  recordSkippedRuleVisitor,
  resetCompiledVisitor,
  VISITOR_EMPTY,
  VISITOR_CFG,
} from "./visitor.ts";

import { walkProgram, ancestors } from "../generated/walk.js";

import type { VisitFn, EnterExit } from "./visitor.ts";
import type { AfterHook, BufferWithArrays } from "./types.ts";
import type { RuleTiming } from "./timing.ts";

// Buffers cache.
//
// All buffers sent from Rust are stored in this array, indexed by `bufferId` (also sent from Rust).
// Buffers are only added to this array, never removed, so no buffers will be garbage collected
// until the process exits.
export const buffers: (BufferWithArrays | null)[] = [];

const PROGRAM_TYPE_ID = NODE_TYPE_IDS_MAP.get("Program")!;
const PROG_MASK_0 = PROGRAM_TYPE_ID >>> 5 === 0 ? 1 << (PROGRAM_TYPE_ID & 31) : 0;
const PROG_MASK_1 = PROGRAM_TYPE_ID >>> 5 === 1 ? 1 << (PROGRAM_TYPE_ID & 31) : 0;
const PROG_MASK_2 = PROGRAM_TYPE_ID >>> 5 === 2 ? 1 << (PROGRAM_TYPE_ID & 31) : 0;
const PROG_MASK_3 = PROGRAM_TYPE_ID >>> 5 === 3 ? 1 << (PROGRAM_TYPE_ID & 31) : 0;
const PROG_MASK_4 = PROGRAM_TYPE_ID >>> 5 === 4 ? 1 << (PROGRAM_TYPE_ID & 31) : 0;
const PROG_MASK_5 = PROGRAM_TYPE_ID >>> 5 === 5 ? 1 << (PROGRAM_TYPE_ID & 31) : 0;

// Array of `after` hooks to run after traversal. This array reused for every file.
const afterHooks: AfterHook[] = [];

// Reusable property descriptor for updating `options` value on rule context objects.
// `value` is updated before each call. Other attributes are omitted to retain existing values.
const OPTIONS_DESCRIPTOR: PropertyDescriptor = { value: null };

/**
 * Lint a file.
 *
 * Main logic is in separate function `lintFileImpl`, because V8 cannot optimize functions containing try/catch.
 *
 * @param filePath - Absolute path of file being linted
 * @param bufferId - ID of buffer containing file data
 * @param buffer - Buffer containing file data, or `null` if buffer with this ID was previously sent to JS
 * @param ruleIds - IDs of rules to run on this file
 * @param optionsIds - IDs of options to use for rules on this file, in same order as `ruleIds`
 * @param settingsJSON - Settings for this file, as JSON string
 * @param globalsJSON - Globals for this file, as JSON string
 * @param collectTimings - Whether to collect per-rule timing information
 * @param workspaceUri - Workspace URI (`null` in CLI, string in LSP)
 * @returns Diagnostics and optional timing records, or an error serialized to JSON
 */
export function lintFile(
  filePath: string,
  bufferId: number,
  buffer: ArrayBuffer | null,
  ruleIds: number[],
  optionsIds: number[],
  settingsJSON: string,
  globalsJSON: string,
  collectTimings: boolean,
  workspaceUri: string | null,
): string | null {
  const start = collectTimings ? performance.now() : 0;
  const timings: RuleTiming[] | null = collectTimings ? [] : null;

  try {
    lintFileImpl(
      filePath,
      bufferId,
      buffer,
      ruleIds,
      optionsIds,
      settingsJSON,
      globalsJSON,
      workspaceUri,
      timings,
    );

    let ret: string | null = null;

    if (timings !== null) {
      const runtimeMs = performance.now() - start;
      ret = JSON.stringify({ Success: { diagnostics, timings: { rules: timings, runtimeMs } } });
    } else if (diagnostics.length !== 0) {
      // Avoid JSON serialization in common case that there are no diagnostics to report
      // Note: `messageId` field of `DiagnosticReport` is not needed on Rust side, but we assume it's cheaper to leave it
      // in place and let `serde` skip over it on Rust side, than to iterate over all diagnostics and remove it here.
      ret = JSON.stringify({ Success: { diagnostics } });
    }

    // Empty `diagnostics` array, so it starts empty when linting next file
    diagnostics.length = 0;
    resetFile();

    return ret;
  } catch (err) {
    runAfterHooks(false);

    const timingOutput =
      timings === null ? undefined : { rules: timings, runtimeMs: performance.now() - start };
    const message = getErrorMessage(err);
    const failure = { Failure: { message, timings: timingOutput } };

    clearStateAfterError();

    return JSON.stringify(failure);
  }
}

/**
 * Run rules on a file.
 *
 * @param filePath - Absolute path of file being linted
 * @param bufferId - ID of buffer containing file data
 * @param arrayBuffer - Buffer containing file data, or `null` if buffer with this ID was previously sent to JS
 * @param ruleIds - IDs of rules to run on this file
 * @param optionsIds - IDs of options to use for rules on this file, in same order as `ruleIds`
 * @param settingsJSON - Settings for this file, as JSON string
 * @param globalsJSON - Globals for this file, as JSON string
 * @param workspaceUri - Workspace URI (`null` in CLI, string in LSP)
 * @param timings - Timing accumulators, or `null` if timings are not being collected
 * @throws {Error} If any parameters are invalid
 * @throws {*} If any rule throws
 */
export function lintFileImpl(
  filePath: string,
  bufferId: number,
  arrayBuffer: ArrayBuffer | null,
  ruleIds: number[],
  optionsIds: number[],
  settingsJSON: string,
  globalsJSON: string,
  workspaceUri: string | null,
  timings: RuleTiming[] | null = null,
): void {
  // If new buffer, add it to `buffers` array. Otherwise, get existing buffer from array.
  // Do this before checks below, so the buffer is stored even if there's an error.
  // Rust only sends each buffer once, so if it wasn't stored, later calls with this `bufferId`
  // would find no buffer.
  let buffer: BufferWithArrays;
  if (arrayBuffer === null) {
    // Rust will only send a `bufferId` alone, if it previously sent a buffer with this same ID
    buffer = buffers[bufferId]!;
  } else {
    // `arrayBuffer` is `BLOCK_SIZE` bytes. Views only cover the first `BUFFER_SIZE` bytes,
    // which excludes `ChunkFooter`, so it can't be accidentally overwritten on JS side.
    buffer = new Uint8Array(arrayBuffer, 0, BUFFER_SIZE) as BufferWithArrays;
    buffer.int32 = new Int32Array(arrayBuffer, 0, BUFFER_SIZE / 4);
    buffer.float64 = new Float64Array(arrayBuffer, 0, BUFFER_SIZE / 8);

    for (let i = bufferId - buffers.length; i >= 0; i--) {
      buffers.push(null);
    }
    buffers[bufferId] = buffer;
  }

  // Debug asserts that input is valid
  debugAssert(
    typeof filePath === "string" && filePath.length > 0,
    "`filePath` should be a non-empty string",
  );
  debugAssert(Array.isArray(ruleIds) && ruleIds.length > 0, "`ruleIds` should be non-empty array");
  debugAssert(Array.isArray(optionsIds), "`optionsIds` should be an array");
  debugAssert(
    ruleIds.length === optionsIds.length,
    "`ruleIds` and `optionsIds` should be same length",
  );

  // The order rules run in is indeterminate.
  // To make order predictable in tests, in debug builds, sort rules by ID in ascending order.
  // i.e. rules run in same order as they're defined in plugin.
  let ruleIndexes: number[] | undefined;
  if (DEBUG) {
    const rules = ruleIds.map((ruleId, index) => ({ ruleId, optionsId: optionsIds[index], index }));
    rules.sort((rule1, rule2) => rule1.ruleId - rule2.ruleId);
    ruleIds = rules.map((rule) => rule.ruleId);
    optionsIds = rules.map((rule) => rule.optionsId);
    ruleIndexes = rules.map((rule) => rule.index);
  }

  // Switch to requested workspace.
  // In CLI, `workspaceUri` is `null`, and there's only 1 workspace, so no need to switch.
  // In LSP, there can be multiple workspaces, so we need to switch if we're not already in the right one.
  if (workspaceUri !== null) switchWorkspace(workspaceUri);
  debugAssertIsNonNull(allOptions, "`allOptions` should be initialized");

  // Pass file path to context module, so `Context`s know what file is being linted
  setupFileContext(filePath);

  // Pass buffer to source code module, so it can decode source text and deserialize AST on demand.
  //
  // We don't want to do this eagerly, because all rules might return empty visitors,
  // or `createOnce` rules might return `false` from their `before` hooks.
  // In such cases, the AST doesn't need to be walked, so we can skip deserializing it.
  //
  // But... source text and AST can be accessed in body of `create` method, or `before` hook, via `context.sourceCode`.
  // So we pass the buffer to source code module here, so it can decode source text / deserialize AST on demand.
  const hasBOM = buffer[HAS_BOM_FLAG_POS] === 1;
  setupSourceForFile(buffer, hasBOM);

  // Pass settings and globals JSON to modules that handle them
  setSettingsForFile(settingsJSON);
  setGlobalsForFile(globalsJSON);

  // Get visitors for this file from all rules
  for (let i = 0, len = ruleIds.length; i < len; i++) {
    const ruleId = ruleIds[i];
    debugAssert(ruleId < registeredRules.length, "Rule ID out of bounds");
    const ruleDetails = registeredRules[ruleId];

    // Set `ruleIndex` for rule. It's used when sending diagnostics back to Rust.
    // In debug build, use `ruleIndexes`, because `ruleIds` has been re-ordered.
    const ruleIndex = DEBUG ? ruleIndexes![i] : i;
    ruleDetails.ruleIndex = ruleIndex;
    let timing: RuleTiming | undefined;
    if (timings !== null) {
      timing = { ruleIndex, durationMs: 0, calls: 0 };
      timings.push(timing);
    }

    // Set `options` for rule
    const optionsId = optionsIds[i];
    debugAssert(optionsId < allOptions.length, "Options ID out of bounds");

    // If the rule has no user-provided options, use the plugin-provided default
    // options (which falls back to `DEFAULT_OPTIONS`).
    // Reuse `OPTIONS_DESCRIPTOR` object to avoid unnecessarily creating a temporary object each time.
    const nextOptions =
      optionsId === DEFAULT_OPTIONS_ID ? ruleDetails.defaultOptions : allOptions[optionsId];
    if (ruleDetails.context.options !== nextOptions) {
      OPTIONS_DESCRIPTOR.value = nextOptions;
      Object.defineProperty(ruleDetails.context, "options", OPTIONS_DESCRIPTOR);
    }

    let { visitor } = ruleDetails;
    if (visitor === null) {
      // Rule defined with `create` method
      debugAssertIsNonNull(ruleDetails.rule.create);
      visitor =
        timing === undefined
          ? ruleDetails.rule.create(ruleDetails.context)
          : timeCall(timing, () => ruleDetails.rule.create!(ruleDetails.context));
    } else {
      // Rule defined with `createOnce` method
      const { beforeHook, afterHook } = ruleDetails;
      if (beforeHook !== null) {
        // If `before` hook returns `false`, skip this rule (reserving empty slots so the cached plan stays shared)
        const shouldRun = timing === undefined ? beforeHook() : timeCall(timing, beforeHook);
        if (shouldRun === false) {
          if (timing === undefined) recordSkippedRuleVisitor(ruleDetails);
          continue;
        }
      }
      // Note: If `before` hook returned `false`, `after` hook is not called
      if (afterHook !== null) {
        afterHooks.push(timing === undefined ? afterHook : wrapTimedFunction(afterHook, timing));
      }
    }

    recordRuleVisitor(visitor, ruleDetails, timing);
  }

  const { int32 } = buffer;
  const m0 = int32[NODE_MASK_0_POS_32];
  const m1 = int32[NODE_MASK_1_POS_32];
  const m2 = int32[NODE_MASK_2_POS_32];
  const m3 = int32[NODE_MASK_3_POS_32];
  const m4 = int32[NODE_MASK_4_POS_32];
  const m5 = int32[NODE_MASK_5_POS_32];

  // Visit AST.
  // Skip AST deserialization and traversal if no active listeners exist, or if the active rules'
  // 192-bit ESTree node type mask does not intersect the file's `EstreeNodeTypeMask` from Rust.
  const visitorState = finalizeCompiledVisitor();
  if (visitorState !== VISITOR_EMPTY) {
    const hit0 = activeVisitorMask0 & m0;
    const hit1 = activeVisitorMask1 & m1;
    const hit2 = activeVisitorMask2 & m2;
    const hit3 = activeVisitorMask3 & m3;
    const hit4 = activeVisitorMask4 & m4;
    const hit5 = activeVisitorMask5 & m5;

    if ((hit0 | hit1 | hit2 | hit3 | hit4 | hit5) !== 0) {
      const nonProgHits =
        (hit0 & ~PROG_MASK_0)
        | (hit1 & ~PROG_MASK_1)
        | (hit2 & ~PROG_MASK_2)
        | (hit3 & ~PROG_MASK_3)
        | (hit4 & ~PROG_MASK_4)
        | (hit5 & ~PROG_MASK_5);

      if (nonProgHits === 0 && visitorState !== VISITOR_CFG) {
        // Only `Program` / `Program:exit` can match on this file: skip full AST deserialization and tree walk
        if (ast === null) initAstShell();
        debugAssertIsNonNull(ast);
        const progEntry = compiledVisitor[PROGRAM_TYPE_ID] as EnterExit | null;
        if (progEntry !== null) {
          const { enter, exit } = progEntry;
          if (enter !== null) enter(ast);
          if (exit !== null) exit(ast);
        }
      } else {
        ensureFullAst();
        debugAssertIsNonNull(ast);

        debugAssert(ancestors.length === 0, "`ancestors` should be empty before walking AST");

        if (visitorState === VISITOR_CFG) {
          walkProgramWithCfg(ast, compiledVisitor);
        } else {
          walkProgram(ast, compiledVisitor as (VisitFn | EnterExit | null)[]);
        }

        debugAssert(ancestors.length === 0, "`ancestors` should be empty after walking AST");
      }
    }

    // Reset compiled visitor, ready for next file
    resetCompiledVisitor();
  }

  // Run any `after` hooks
  runAfterHooks(true);

  if (DEBUG && buffer[HAS_NODE_MASK_FLAG_POS] === 1) {
    ensureFullAst();
    debugAssertIsNonNull(ast);
    debugVerifyFileNodeMask(ast as unknown as Record<string, unknown>, m0, m1, m2, m3, m4, m5);
  }
}

/**
 * In debug builds, verify that every ESTree node present in the deserialized JS AST
 * had its bit set in Rust's `EstreeNodeTypeMask`.
 */
function debugVerifyFileNodeMask(
  root: Record<string, unknown>,
  m0: number,
  m1: number,
  m2: number,
  m3: number,
  m4: number,
  m5: number,
): void {
  const masks = [m0, m1, m2, m3, m4, m5];
  const stack: Record<string, unknown>[] = [root];
  while (stack.length > 0) {
    const node = stack.pop()!;
    const nodeType = node.type;
    if (typeof nodeType !== "string") continue;
    const typeId = NODE_TYPE_IDS_MAP.get(nodeType);
    if (typeId !== undefined) {
      const hasBit = (masks[typeId >> 5] & (1 << (typeId & 31))) !== 0;
      debugAssert(
        hasBit,
        `EstreeNodeTypeMask missing bit for deserialized ESTree node \`${nodeType}\` (typeId=${typeId})`,
      );
    }
    const keys = (visitorKeys as Record<string, readonly string[] | undefined>)[nodeType];
    if (keys === undefined) continue;
    for (let i = 0; i < keys.length; i++) {
      const child = node[keys[i]];
      if (Array.isArray(child)) {
        for (let j = 0; j < child.length; j++) {
          const elem = child[j] as Record<string, unknown> | null;
          if (elem !== null && typeof elem === "object") stack.push(elem);
        }
      } else if (child !== null && typeof child === "object") {
        stack.push(child as Record<string, unknown>);
      }
    }
  }
}

/**
 * Run any `after` hooks.
 *
 * Rules using `before` and `after` hooks likely maintain some internal state in their `createOnce` method.
 * To keep that state in sync, it's critical that `after` hooks always run, even if an error is thrown during any of:
 *
 * 1. A later rule's `before` hook.
 * 2. AST walk.
 * 3. An earlier rule's `after` hook.
 *
 * So if any `after` hook throws an error, this function continues running remaining hooks, and re-throws the error
 * only at the very end. This ensures an error in one rule does not affect any other rules.
 *
 * This function is called by `resetStateAfterError` to ensure `after` hooks are run no matter where an error occurs.
 *
 * @param shouldThrowIfError - `true` if any errors thrown in after hooks should be re-thrown
 */
function runAfterHooks(shouldThrowIfError: boolean) {
  const afterHooksLen = afterHooks.length;
  if (afterHooksLen === 0) return;

  // Run `after` hooks
  let error: unknown;
  let didError = false;

  for (let i = 0; i < afterHooksLen; i++) {
    try {
      // Don't call hook with `afterHooks` array as `this`, or user could mess with it
      (0, afterHooks[i])();
    } catch (err) {
      if (didError === false) {
        error = err;
        didError = true;
      }
    }
  }

  // Reset array, ready for next file
  afterHooks.length = 0;

  // If error was thrown in any `after` hooks, re-throw it
  if (didError && shouldThrowIfError) throw error;
}

/**
 * Reset file context, source, AST, and settings, to free memory.
 */
export function resetFile() {
  resetFileContext();
  resetSourceAndAst();
  resetSettings();
  resetGlobals();
  resetWeakMaps();
}

/**
 * After an error, reset global state which otherwise may not be left
 * in the correct initial state for linting the next file.
 */
export function resetStateAfterError() {
  // This function must never throw, so call `runAfterHooks` with `false` to swallow any errors
  runAfterHooks(false);

  clearStateAfterError();
}

function clearStateAfterError() {
  // In case error occurred during visitor compilation or traversal, clear staged and active visitor state
  // so no leftovers bleed into the next file.
  resetCompiledVisitor();

  diagnostics.length = 0;
  ancestors.length = 0;
  resetFile();
  resetCfgWalk();
}
