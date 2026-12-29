import { decode } from "@jridgewell/sourcemap-codec";

const VERBATIM = 0;
const ATOM = 1;

/** Convert the source map of a compiler to content mapper mappings. */
export function mappingsFromSourceMap(generated, original, map) {
  const generatedLines = lineStarts(generated);
  const originalLines = lineStarts(original);
  const segments = decode(map.mappings).flatMap((line, index) =>
    line.map((segment) => ({
      start: generatedLines[index] + segment[0],
      original: segment.length > 1 ? originalLines[segment[2]] + segment[3] : undefined,
    })),
  );

  const mappings = [];
  for (const [index, { start, original: originalStart }] of segments.entries()) {
    const end = segments[index + 1]?.start ?? generated.length;
    if (originalStart === undefined || start >= end) continue;

    let length = 0;
    while (
      start + length < end
      && isSameCharacter(generated, start, original, originalStart, length)
    ) {
      length += generated.codePointAt(start + length) > 0xffff ? 2 : 1;
    }
    if (length > 0) {
      mappings.push([start, length, originalStart, length, VERBATIM]);
      continue;
    }
    const virtualLength = Math.min(tokenLength(generated, start), end - start);
    const originalLength = tokenLength(original, originalStart);
    if (virtualLength > 0 && originalLength > 0) {
      mappings.push([start, virtualLength, originalStart, originalLength, ATOM]);
    }
  }
  return mappings;
}

function isSameCharacter(a, aStart, b, bStart, length) {
  const character = a.codePointAt(aStart + length);
  return character !== undefined && character === b.codePointAt(bStart + length);
}

function tokenLength(text, start) {
  const token = /[\p{ID_Continue}$]+|[^]/uy;
  token.lastIndex = start;
  return token.exec(text)?.[0].length ?? 0;
}

function lineStarts(text) {
  return [0, ...Array.from(text.matchAll(/\n/g), ({ index }) => index + 1)];
}
