import { rawTransferSupported as rawTransferSupportedBinding } from "../bindings.js";

let rawTransferIsSupported = null;

/**
 * Returns `true` if `rawTransfer` option is supported.
 *
 * Raw transfer is only supported on 64-bit little-endian systems with sufficient virtual address space
 * (on Linux/Android, `RLIMIT_AS` / `ulimit -v` must be unlimited or at least 16 GiB).
 * It also requires the JS runtime to support external `ArrayBuffer`s (e.g. Electron does not).
 *
 * No way to detect this on JS side, so call a function on Rust side to find out.
 *
 * @returns {boolean} - `true` if raw transfer is supported on this platform
 */
export function rawTransferSupported() {
  if (rawTransferIsSupported === null) rawTransferIsSupported = rawTransferSupportedBinding();
  return rawTransferIsSupported;
}
