import {
  commitBuffer,
  createBuffer,
  rawTransferSupported as rawTransferSupportedBinding,
  parseRawSync,
} from "../bindings.js";
import { debugAssert, debugAssertIsNonNull } from "../utils/asserts.ts";
import { buffers } from "../plugins/lint.ts";
import {
  BUFFER_SIZE,
  DATA_POINTER_POS_32,
  ACTIVE_SIZE,
  SOURCE_PADDING,
  SOURCE_ALIGNMENT,
  COMMITTED_START_POINTER_POS,
} from "../generated/constants.ts";

import type { BufferViews } from "../plugins/types.ts";
import type { ParserOptions as ParseOptions } from "../bindings.js";

export type { ParseOptions };

// 1 GiB
const ONE_GIB = 1 << 30;

// Text encoder for encoding source text into buffer
const textEncoder = new TextEncoder();

// Buffer for raw transfer
let buffer: BufferViews | null = null;

// View of the bottom 32 bits of the pointer to start of the buffer's committed region,
// which is stored in `ChunkFooter`. That's the offset of start of the committed region.
let committedStartView: Int32Array | null = null;

// Whether raw transfer is supported
let rawTransferIsSupported: boolean | null = null;

/**
 * Parser source text into buffer.
 * @param path - Path of file to parse
 * @param sourceText - Source text to parse
 * @param options - Parsing options
 * @throws {Error} If raw transfer is not supported on this platform, or parsing failed
 */
export function parse(path: string, sourceText: string, options?: ParseOptions) {
  if (!rawTransferSupported()) {
    throw new Error(
      "`RuleTester` is not supported on 32-bit or big-endian systems, "
        + "or runtimes that do not support external `ArrayBuffer`s (e.g. Electron)",
    );
  }

  // Initialize buffer, if not already
  if (buffer === null) initBuffer();
  debugAssertIsNonNull(buffer);
  debugAssertIsNonNull(committedStartView);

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

  const arrayBuffer = buffer.uint8.buffer;

  // On Linux and Windows, memory in the buffer is committed lazily, and the committed region
  // grows downwards from end of the buffer. Memory before the start of the committed region
  // must not be written to.
  // If the source text would start before the committed region, commit more memory.
  // On other platforms, start of the committed region is fixed, close to start of the buffer,
  // so this branch is never taken.
  const committedStartPos = committedStartView[0];
  if (sourceStartPos < committedStartPos) commitBuffer(arrayBuffer, sourceStartPos);

  const sourceBuffer = new Uint8Array(arrayBuffer, sourceStartPos, maxSourceByteLen);
  const { read, written: sourceByteLen } = textEncoder.encodeInto(sourceText, sourceBuffer);
  if (read !== sourceText.length) throw new Error("Failed to write source text into buffer");
  debugAssert(sourceByteLen <= maxSourceByteLen);

  // Source text is all ASCII if its length in UTF-8 bytes is equal to its length in UTF-16 units
  const sourceIsAscii = sourceByteLen === sourceText.length;

  // Parse into buffer
  parseRawSync(path, arrayBuffer, sourceStartPos, sourceByteLen, sourceIsAscii, options);

  // Check parsing succeeded.
  // 0 is used as sentinel value to indicate parsing failed.
  // TODO: Get parsing error details from Rust to display nicely.
  const programOffset = buffer.int32[DATA_POINTER_POS_32];
  if (programOffset === 0) throw new Error("Parsing failed");
}

/**
 * Create a buffer which is 2 GiB in size, with its start aligned on 4 GiB.
 *
 * Store it in `buffer`, and also in `buffers` array, so it's accessible to `lintFileImpl` by passing `0`as `bufferId`.
 *
 * The buffer is created on Rust side, as an `ArrayBuffer` of `BLOCK_SIZE` bytes.
 * Rust side frees its memory when the `ArrayBuffer` is garbage collected.
 *
 * `buffer` is an object containing `uint8`, `int32` and `float64` views of the `ArrayBuffer`
 * (see `BufferViews`). The views are `BUFFER_SIZE` bytes, which excludes `ChunkFooter`.
 * This ensures this critical data cannot be accidentally overwritten on JS side.
 * We pass the `ArrayBuffer` (`buffer.uint8.buffer`) to Rust.
 * `committedStartView` is a view of the bottom 32 bits of the pointer to start of the buffer's committed region,
 * which is stored in `ChunkFooter`.
 *
 * Note: On systems with virtual memory, this only consumes *virtual* memory.
 * It does not consume physical memory until data is actually written to the buffer.
 * Physical memory consumed corresponds to the quantity of data actually written.
 */
export function initBuffer() {
  // Create buffer
  const arrayBuffer = createBuffer();
  buffer = {
    uint8: new Uint8Array(arrayBuffer, 0, BUFFER_SIZE),
    int32: new Int32Array(arrayBuffer, 0, BUFFER_SIZE / 4),
    float64: new Float64Array(arrayBuffer, 0, BUFFER_SIZE / 8),
  };

  committedStartView = new Int32Array(arrayBuffer, COMMITTED_START_POINTER_POS, 1);

  // Store in `buffers`, at index 0
  debugAssert(buffers.length === 0, "`buffers` array should be empty");
  buffers.push(buffer);
}

/**
 * Returns `true` if raw transfer is supported.
 *
 * Raw transfer is only supported on 64-bit little-endian systems.
 * It also requires the JS runtime to support external `ArrayBuffer`s (e.g. Electron does not).
 *
 * No way to detect this on JS side, so call a function on Rust side to find out.
 *
 * @returns `true` if raw transfer is supported on this platform
 */
function rawTransferSupported(): boolean {
  if (rawTransferIsSupported === null) rawTransferIsSupported = rawTransferSupportedBinding();
  return rawTransferIsSupported;
}
