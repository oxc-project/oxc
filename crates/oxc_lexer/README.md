# Oxc Lexer

A spec compliant standalone lexer for JS/JSX/TS

## Overview

- SIMD on x86_64 (AVX2), aarch64 (Neon) and wasm32 (SIMD128, with `-C target-feature=+simd128`), scalar on every other platform.

## Ambiguity Handling

Some characters depend on context: `/` is a regex or division, `<` opens JSX or type arguments or is less-than, and `>>` closes two type argument lists or is a shift.

| Level | Decided by                                       | Example                                                |
| ----- | ------------------------------------------------ | ------------------------------------------------------ |
| 1     | The token before it                              | `return /abc/g` is a regex                             |
| 2     | The token before the matching `(`                | `if (t) /abc/g` is a regex, `f(t) / 2` is division     |
| 3     | Walking forward from the nearest statement start | `await /abc/g` is a regex only if `await` is a keyword |

Level 3 covers questions about parser state, like whether a `}` closed a block or an object, and whether `yield` / `await` are keywords.

The worst case is O(N), even if every site needs level 3. Each scan has a step cap. Past the cap, a per-file table answers level 2, and a single walk from the start of the file answers level 3. That walk only moves forward.
