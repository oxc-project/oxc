// String literal printing (port of `str.rs`, pretty mode: fixed quote).

import { CAT_OTHER } from "./categories.ts";
import { write, writeNoLast, writeWithMapNoLast } from "./write.ts";
import { debugAssert } from "../asserts.ts";

import type { State } from "../state.ts";
import type { UnnamedMappableNode } from "./types.ts";

/**
 * Characters or sequences which may need escaping or special handling.
 *
 * The quote is fixed to `"` in pretty mode, so `'` and `` ` `` are deliberately absent -
 * they are never escaped, and must not drag a string onto the slow path.
 */
const STRING_ESCAPE_REGEX =
  // eslint-disable-next-line no-control-regex
  /[\x00-\x1F\x7F\\"\u2028\u2029\xA0\uD800-\uDFFF]|<\/script/i;

/**
 * Print a string literal, quotes and all.
 *
 * Pretty mode always uses double quotes, matching Oxc's default options, so there is no quote to choose.
 * Almost no string needs escaping, so the scan for characters or sequences which do is all that happens on the common path.
 *
 * @param state - Printer state
 * @param value - String to print
 * @param start - Start offset of `node` in the source, for the source mapping
 * @param end - End offset of `node` in the source, for the source mapping
 * @param node - Node the string is mapped to
 */
export function printString(
  state: State,
  value: string,
  start: number,
  end: number,
  node: UnnamedMappableNode,
): void {
  // Quote is fixed - double, matching `oxc_codegen`'s default option
  writeWithMapNoLast(state, '"', start, end, node);

  // Almost no string needs escaping, so the loop which performs escaping sits in its own function
  if (!STRING_ESCAPE_REGEX.test(value)) {
    writeNoLast(state, value);
  } else {
    printEscapedStringContents(state, value);
  }

  write(state, '"', CAT_OTHER);
}

/**
 * Print the contents of a string which contains at least one character needing an escape.
 *
 * Runs of ordinary characters are copied in chunks rather than one at a time, so the cost is in
 * the escapes rather than the length. Kept out of `printString` because it almost never runs.
 *
 * @param state - Printer state
 * @param value - String to print, which needs escaping
 */
function printEscapedStringContents(state: State, value: string): void {
  let chunkStart = 0;

  const { length } = value;
  for (let i = 0; i < length; i++) {
    let escape: string | null = null;

    const code = value.charCodeAt(i);
    switch (code) {
      case 92:
        escape = "\\\\";
        break;
      case 34: // "
        escape = '\\"';
        break;
      case 60: // <
        // `</script` -> `<\/script`
        if (/^<\/script/i.test(value.slice(i, i + 8))) {
          escape = "<\\";
          break;
        }
        continue;
      case 0x2028:
        escape = "\\u2028";
        break;
      case 0x2029:
        escape = "\\u2029";
        break;
      case 0xa0:
        escape = "\\xA0";
        break;
      default:
        if (code < 32 || code === 127) {
          escape = escapeControl(value, i);
          break;
        }
        if (code >= 0xd800 && code <= 0xdfff) {
          // Escape lone surrogates. Paired surrogates pass through.
          if (code <= 0xdbff && i + 1 < length) {
            const next = value.charCodeAt(i + 1);
            if (next >= 0xdc00 && next <= 0xdfff) {
              // Valid pair, both halves stay in the chunk
              i++;
              continue;
            }
          }
          escape = "\\u" + code.toString(16);
          break;
        }

        continue;
    }

    debugAssert(escape != null);

    writeNoLast(state, value.slice(chunkStart, i));
    writeNoLast(state, escape);
    chunkStart = i + 1;
  }

  writeNoLast(state, value.slice(chunkStart));
}

function escapeControl(value: string, index: number): string {
  const code = value.charCodeAt(index);
  switch (code) {
    case 0: {
      const next = value.charCodeAt(index + 1);
      return next >= 48 && next <= 57 ? "\\x00" : "\\0";
    }
    case 8:
      return "\\b";
    case 9:
      return "\\t";
    case 10:
      return "\\n";
    case 11:
      return "\\v";
    case 12:
      return "\\f";
    case 13:
      return "\\r";
    default:
      return "\\x" + code.toString(16).toUpperCase().padStart(2, "0");
  }
}

// Line continuations stay intact. A tab can also stay raw in a template.
// eslint-disable-next-line no-control-regex
const TEMPLATE_CONTROL = /[\x00-\x08\x0B\x0C\x0E-\x1F\x7F]/g;
// eslint-disable-next-line no-control-regex
const DIRECTIVE_CONTROL = /[\x00-\x09\x0B\x0C\x0E-\x1F\x7F]/g;

function replaceControl(_match: string, index: number, raw: string): string {
  // Reuse an unpaired backslash immediately before the control character.
  let start = index;
  while (start > 0 && raw[start - 1] === "\\") start--;
  return escapeControl(raw, index).slice((index - start) % 2);
}

export function escapeDirective(raw: string): string {
  return raw.replace(DIRECTIVE_CONTROL, replaceControl);
}

export function escapeTemplateRaw(raw: string, tagged: boolean): string {
  // Tags can observe the raw text through `strings.raw`.
  if (!tagged) raw = raw.replace(TEMPLATE_CONTROL, replaceControl);
  if (raw.includes("</")) raw = raw.replace(/<\/(script)/gi, "<\\/$1");
  return raw;
}
