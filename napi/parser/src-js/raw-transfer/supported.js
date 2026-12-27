import { rawTransferSupported as rawTransferSupportedBinding } from "../bindings.js";

let rawTransferIsSupported = null;

/**
 * Returns `true` if `rawTransfer` option is supported.
 *
 * Raw transfer is only supported on 64-bit little-endian systems.
 * It also requires the JS runtime to support external `ArrayBuffer`s (e.g. Electron does not).
 * On Unix, it requires the process's maximum address space (`RLIMIT_AS` / `ulimit -v`)
 * to be unlimited, or at least 16 GiB.
 *
 * No way to detect this on JS side, so call a function on Rust side to find out.
 *
 * @returns {boolean} - `true` if raw transfer is supported on this platform
 */
export function rawTransferSupported() {
  if (rawTransferIsSupported === null) rawTransferIsSupported = rawTransferSupportedBinding();
  return rawTransferIsSupported;
}
