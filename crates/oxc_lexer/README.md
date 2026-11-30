# Oxc Lexer

A spec compliant standalone lexer for JS/JSX/TS.

## Overview

- Test262 compliant.
- TS/JSX Working
- UTF-8 validation costs 0.15CPB (Cycles per byte), optional parameter.
- SIMD on x86_64 (AVX2), aarch64 (Neon) and wasm32 (SIMD128, with `-C target-feature=+simd128`), scalar on every other platform.
- Regex vs Division cases should be handled even in pathological cases.
