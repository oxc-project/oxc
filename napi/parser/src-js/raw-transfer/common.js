import os from "node:os";
import {
  BUFFER_SIZE,
  ACTIVE_SIZE,
  SOURCE_PADDING,
  SOURCE_ALIGNMENT,
  COMMITTED_START_POINTER_POS,
  IS_TS_FLAG_POS,
} from "../generated/constants.js";
import {
  commitBuffer,
  createBuffer as createBufferBinding,
  parseRaw as parseRawBinding,
  parseRawSync as parseRawSyncBinding,
} from "../bindings.js";
import { rawTransferSupported } from "./supported.js";

// Throw an error if running on a platform which raw transfer doesn't support.
//
// Note: This module is lazy-loaded only when user calls `parseSync` or `parseAsync` with
// `rawTransfer` or `experimentalLazy` options, or calls `experimentalGetLazyVisitor`.
if (!rawTransferSupported()) {
  throw new Error(
    "`rawTransfer` and `experimentalLazy` options are not supported on 32-bit or big-endian systems, "
      + "or runtimes that do not support external `ArrayBuffer`s (e.g. Electron)",
  );
}

/**
 * Parse JS/TS source synchronously on current thread using raw transfer.
 *
 * Convert the buffer returned by Rust to a JS object with provided `convert` function.
 *
 * This function contains logic shared by both `parseSyncRaw` and `parseSyncLazy`.
 *
 * @param {string} filename - Filename
 * @param {string} sourceText - Source text of file
 * @param {Object} options - Parsing options
 * @param {function} convert - Function to convert the buffer returned from Rust into a JS object
 * @returns {Object} - The return value of `convert`
 */
export function parseSyncRawImpl(filename, sourceText, options, convert) {
  const { buffer, sourceStartPos, sourceByteLen } = prepareRaw(sourceText);

  // Source text is all ASCII if its length in UTF-8 bytes is equal to its length in UTF-16 units
  const sourceIsAscii = sourceByteLen === sourceText.length;

  parseRawSyncBinding(
    filename,
    buffer.uint8.buffer,
    sourceStartPos,
    sourceByteLen,
    sourceIsAscii,
    options,
  );

  return convert(buffer, sourceText, sourceStartPos, sourceByteLen, options);
}

// User should not schedule more async tasks than there are available CPUs, as it hurts performance,
// but it's a common mistake in async JS code to do exactly that.
//
// That anti-pattern looks like this when applied to Oxc:
//
// ```js
// const asts = await Promise.all(
//   files.map(
//     async (filename) => {
//       const sourceText = await fs.readFile(filename, 'utf8');
//       const ast = await oxc.parseAsync(filename, sourceText);
//       return ast;
//     }
//   )
// );
// ```
//
// In most cases, that'd just result in a bit of degraded performance, and higher memory use because
// of loading sources into memory prematurely.
//
// However, raw transfer uses a buffer for each parsing operation, which reserves a large block
// of virtual memory (between 2 GiB and 6 GiB, depending on platform). Most of the memory pages
// in those buffers are never touched, so this does not consume a huge amount of physical memory,
// but it does still consume virtual memory.
//
// If we allowed creating a large number of buffers simultaneously, it would quickly consume
// virtual memory space and risk memory exhaustion. The code above would exhaust all of bottom half
// (heap) of 48-bit virtual memory space if `files.length >= 32_768` (`>= 21_845` on Windows).
// This is not a number which is unrealistic in real world code.
//
// To guard against this possibility, we implement a simple queue.
// No more than `os.availableParallelism()` files can be parsed simultaneously, and any further calls to
// `parseAsyncRaw` will be put in a queue, to execute once other tasks complete.
//
// Fallback to `os.cpus().length` on versions of NodeJS prior to v18.14.0, which do not support
// `os.availableParallelism`.
let availableCores = os.availableParallelism ? os.availableParallelism() : os.cpus().length;
const queue = [];

/**
 * Parse JS/TS source asynchronously using raw transfer.
 *
 * Convert the buffer returned by Rust to a JS object with provided `convert` function.
 *
 * Queues up parsing operations if more calls than number of CPU cores (see above).
 *
 * This function contains logic shared by both `parseAsyncRaw` and `parseAsyncLazy`.
 *
 * @param {string} filename - Filename
 * @param {string} sourceText - Source text of file
 * @param {Object} options - Parsing options
 * @param {function} convert - Function to convert the buffer returned from Rust into a JS object.
 * @returns {Object} - The return value of `convert`
 */
export async function parseAsyncRawImpl(filename, sourceText, options, convert) {
  // Wait for a free CPU core if all CPUs are currently busy.
  //
  // Note: `availableCores` is NOT decremented if have to wait in the queue first,
  // and NOT incremented when parsing completes and it runs next task in the queue.
  //
  // This is to avoid a race condition if `parseAsyncRaw` is called during the microtick in between
  // `resolve` being called below, and the promise resolving here. In that case the new task could
  // start running, and then the promise resolves, and the queued task also starts running.
  // We'd then have `availableParallelism() + 1` tasks running simultaneously. Potentially, this could
  // happen repeatedly, with the number of tasks running simultaneously ever-increasing.
  if (availableCores === 0) {
    // All CPU cores are busy. Put this task in queue and wait for capacity to become available.
    await new Promise((resolve, _reject) => {
      queue.push(resolve);
    });
  } else {
    // A CPU core is available. Mark core as busy, and run parsing now.
    availableCores--;
  }

  // Parse.
  //
  // `buffer` must not be accessed until `parseRawBinding` resolves.
  // `prepareRaw` takes `buffer` out of the buffer cache, so nothing else can access it until it's returned
  // to the cache (after `convert` has deserialized it, or when a lazy AST is disposed or garbage collected).
  const { buffer, sourceStartPos, sourceByteLen } = prepareRaw(sourceText);

  // Source text is all ASCII if its length in UTF-8 bytes is equal to its length in UTF-16 units
  const sourceIsAscii = sourceByteLen === sourceText.length;

  await parseRawBinding(
    filename,
    buffer.uint8.buffer,
    sourceStartPos,
    sourceByteLen,
    sourceIsAscii,
    options,
  );

  const data = convert(buffer, sourceText, sourceStartPos, sourceByteLen, options);

  // Free the CPU core
  if (queue.length > 0) {
    // Some further tasks waiting in queue. Run the next one.
    // Do not increment `availableCores` (see above).
    const resolve = queue.shift();
    resolve();
  } else {
    // No tasks waiting in queue. This CPU is now free.
    availableCores++;
  }

  return data;
}

const ONE_GIB = 1 << 30;

// We keep a cache of buffers for raw transfer, so we can reuse them as much as possible.
//
// When processing multiple files, it's ideal if can reuse an existing buffer, as it's more likely to
// be warm in CPU cache, it avoids allocations, and it saves work for the garbage collector.
//
// However, we also don't want to keep a load of large buffers around indefinitely using up memory,
// if they're not going to be used again.
//
// We have no knowledge of what pattern over time user may process files in (could be lots in quick
// succession, or more occasionally in a long-running process). So we try to use flexible caching
// strategy which is adaptable to many usage patterns.
//
// We use a 2-tier cache.
// Tier 1 uses strong references, tier 2 uses weak references.
//
// When parsing is complete and the buffer is no longer in use, push it to `buffers` (tier 1 cache).
// Set a timer to clear the cache when no activity for 10 seconds.
//
// When the timer expires, move all the buffers from tier 1 cache into `oldBuffers` (tier 2).
// They are stored there as `WeakRef`s, so the garbage collector is free to reclaim them.
//
// On the next call to `parseSync` or `parseAsync`, promote any buffers in tier 2 cache which were not
// already garbage collected back into tier 1 cache. This is on assumption that parsing one file
// indicates parsing as a whole is an ongoing process, and there will likely be further calls to
// `parseSync` / `parseAsync` in future.
//
// The weak tier 2 cache is because V8 does not necessarily free memory as soon as it's able to be
// freed. We don't want to block it from freeing memory, but if it's not done that yet, there's no
// point creating a new buffer, when one already exists.
const CLEAR_BUFFERS_TIMEOUT = 10_000; // 10 seconds
const buffers = [],
  oldBuffers = [];
let clearBuffersTimeout = null;

const textEncoder = new TextEncoder();

/**
 * Get a buffer (from cache if possible), and copy source text into it.
 *
 * @param {string} sourceText - Source text of file
 * @returns {Object} - Object of form `{ buffer, sourceStartPos, sourceByteLen }`.
 *   - `buffer`: Buffer containing the AST in raw form (see `createBuffer`).
 *   - `sourceStartPos`: Position of first byte of source text in buffer
 *   - `sourceByteLen`: Length of source text in UTF-8 bytes
 *     (which may not be equal to `sourceText.length` if source contains non-ASCII characters).
 */
export function prepareRaw(sourceText) {
  // Cancel timeout for clearing buffers
  if (clearBuffersTimeout !== null) {
    clearTimeout(clearBuffersTimeout);
    clearBuffersTimeout = null;
  }

  // Revive any discarded buffers which have not yet been garbage collected
  if (oldBuffers.length > 0) {
    const revivedBuffers = [];
    for (let oldBuffer of oldBuffers) {
      oldBuffer = oldBuffer.deref();
      if (oldBuffer !== undefined) revivedBuffers.push(oldBuffer);
    }
    oldBuffers.length = 0;
    if (revivedBuffers.length > 0) buffers.unshift(...revivedBuffers);
  }

  // Reuse existing buffer, or create a new one
  const buffer = buffers.length > 0 ? buffers.pop() : createBuffer();

  const arrayBuffer = buffer.uint8.buffer;

  // Write source into end of buffer.
  // Maximum size of a string encoded in UTF-8 is 3 x the length of the string in UTF-16 characters
  // (a source which consists entirely of 3-byte UTF-8 characters).
  // We can't predict how many bytes will be needed exactly in advance of encoding, so we reserve
  // the maximum theoretically possible number of bytes required.
  // `TextEncoder` cannot write into a `Uint8Array` larger than 1 GiB, so size is capped at 1 GiB.
  // Leave `SOURCE_PADDING` bytes free after the source text. Rust side writes zero padding there,
  // which the lexer relies on.
  // Start of source text must be aligned on `SOURCE_ALIGNMENT`, so round it down.
  const maxSourceByteLen = sourceText.length * 3;
  if (maxSourceByteLen > ONE_GIB) throw new Error("Source text is too long");
  const sourceStartPos =
    (ACTIVE_SIZE - SOURCE_PADDING - maxSourceByteLen) & ~(SOURCE_ALIGNMENT - 1);

  // On Linux and Windows, memory in the buffer is committed lazily, and the committed region grows
  // downwards from end of the buffer. Memory before the start of the committed region must not be written to.
  // If the source text would start before the committed region, commit more memory.
  // On other platforms, start of the committed region is fixed, close to start of the buffer,
  // so this branch is never taken.
  const committedStartPos = buffer.committedStartView[0];
  if (sourceStartPos < committedStartPos) commitBuffer(arrayBuffer, sourceStartPos);

  const sourceBuffer = new Uint8Array(arrayBuffer, sourceStartPos, maxSourceByteLen);
  const { read, written: sourceByteLen } = textEncoder.encodeInto(sourceText, sourceBuffer);
  if (read !== sourceText.length) throw new Error("Failed to write source text into buffer");

  return { buffer, sourceStartPos, sourceByteLen };
}

/**
 * Get if AST should be parsed as JS or TS.
 * Rust side sets a `bool` in this position in buffer which is `true` if TS.
 *
 * @param {Object} buffer - Buffer containing AST in raw form (see `createBuffer`)
 * @returns {boolean} - `true` if AST is JS, `false` if TS
 */
export function isJsAst(buffer) {
  return buffer.uint8[IS_TS_FLAG_POS] === 0;
}

/**
 * Return buffer to cache, to be reused.
 * Set a timer to clear buffers.
 *
 * @param {Object} buffer - Buffer (see `createBuffer`)
 * @returns {undefined}
 */
export function returnBufferToCache(buffer) {
  buffers.push(buffer);

  if (clearBuffersTimeout !== null) clearTimeout(clearBuffersTimeout);
  clearBuffersTimeout = setTimeout(clearBuffersCache, CLEAR_BUFFERS_TIMEOUT);
  clearBuffersTimeout.unref();
}

/**
 * Downgrade buffers in tier 1 cache (`buffers`) to tier 2 (`oldBuffers`)
 * so they can be garbage collected.
 *
 * @returns {undefined}
 */
function clearBuffersCache() {
  clearBuffersTimeout = null;

  for (const buffer of buffers) {
    oldBuffers.push(new WeakRef(buffer));
  }
  buffers.length = 0;
}

/**
 * Create a buffer which is 2 GiB in size, with its start aligned on 4 GiB.
 *
 * The buffer is created on Rust side, as an `ArrayBuffer` of `BLOCK_SIZE` bytes.
 * Rust side frees its memory when the `ArrayBuffer` is garbage collected.
 *
 * Returns an object containing views of the `ArrayBuffer`:
 * - `uint8`, `int32` and `float64` views are `BUFFER_SIZE` bytes, which excludes `ChunkFooter`.
 *   This ensures this critical data cannot be accidentally overwritten on JS side.
 * - `committedStartView` is a view of the bottom 32 bits of the pointer to start of the buffer's
 *   committed region, which is stored in `ChunkFooter`. That's the offset of start of the committed
 *   region (see `prepareRaw`).
 *
 * We pass the `ArrayBuffer` (`buffer.uint8.buffer`) to Rust.
 *
 * The views are properties of a plain object, not of the `Uint8Array`. Adding properties to
 * a typed array would change its map (V8's hidden class), and make the initial `Uint8Array` map
 * unstable. V8 can only track the type of object properties containing objects with stable maps.
 *
 * Note: On systems with virtual memory, this only consumes *virtual* memory.
 * It does not consume physical memory until data is actually written to the buffer.
 * Physical memory consumed corresponds to the quantity of data actually written.
 *
 * @returns {Object} - Buffer, of form `{ uint8, int32, float64, committedStartView }`
 */
function createBuffer() {
  const arrayBuffer = createBufferBinding();
  return {
    uint8: new Uint8Array(arrayBuffer, 0, BUFFER_SIZE),
    int32: new Int32Array(arrayBuffer, 0, BUFFER_SIZE / 4),
    float64: new Float64Array(arrayBuffer, 0, BUFFER_SIZE / 8),
    committedStartView: new Int32Array(arrayBuffer, COMMITTED_START_POINTER_POS, 1),
  };
}
