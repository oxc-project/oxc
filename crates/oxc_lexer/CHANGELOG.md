# Changelog

All notable changes to this package will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0).

## [0.164.0] - 2026-12-21

### 🚀 Features

- df042a8 parser: Recognize `@__NOINLINE__` annotations on call expressions (#31678) (Cameron)

### ⚡ Performance

- adee51d lexer: Use boxed slices and arrays for lexer scratch buffers (#31686) (overlookmotel)
- 630a533 lexer: Free old buffers before growing them on all platforms (#31685) (overlookmotel)
- a01373f lexer: Reserve exact buffer capacities on wasm32 (#31616) (LongYinan)

Full release notes: [0.164.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01640---2026-12-21)

## [0.163.0] - 2026-12-14

### 🐛 Bug Fixes

- 491c55a lexer: Read using declarations in JavaScript (#31063) (Shanon Jackson)
- 70df117 lexer: Apply decorators only to the class they decorate (#31062) (Shanon Jackson)
- bb5a7b8 lexer: Limit export default to the declaration right after it (#31061) (Shanon Jackson)
- 901e8f0 lexer: Read let in a single-statement body as a name (#31060) (Shanon Jackson)
- e4205b6 lexer: Read let before a reserved word as a name (#31059) (Shanon Jackson)
- f17a839 lexer: Read words in import and export clauses as names (#31058) (Shanon Jackson)
- 268ffd4 lexer: Continue import and export declarations across line breaks (#31057) (Shanon Jackson)
- 73905fd lexer: End an export clause without from (#31056) (Shanon Jackson)
- 2c05b32 lexer: End only a bare yield at a line break before a closer (#31055) (Shanon Jackson)
- e221dce lexer: End the previous keyword at template heads and yield stars (#31054) (Shanon Jackson)
- b8ee796 lexer: Find no walk anchor in a JSX expression container (#31053) (Shanon Jackson)
- 524d00f lexer: Find no walk anchor at class members named by keywords (#31052) (Shanon Jackson)
- 99e77a6 lexer: Find no walk anchor inside a for head (#31051) (Shanon Jackson)

Full release notes: [0.163.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01630---2026-12-14)

## [0.162.0] - 2026-12-07

### 🚀 Features

- b1abe52 simd, lexer: Introduce `Const` CPU type (#30687) (overlookmotel)

### 📚 Documentation

- 08b341a lexer: Explain ambiguity handling in the README (#30699) (Shanon Jackson)
- 2787923 lexer: Correct stale comment (#30621) (overlookmotel)

Full release notes: [0.162.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01620---2026-12-07)

## [0.161.0] - 2026-11-30

### 💥 BREAKING CHANGES

- e87c19c lexer: [**BREAKING**] Give BigInt literals exact values in a bigints lane (#30199) (Shanon Jackson)

### 🚀 Features

- 663d7fe simd: Add Simd128 CPU feature set for wasm32 (#30532) (Shanon Jackson)

### 🐛 Bug Fixes

- 738a564 lexer: Drop invalid escapes from identifier values (#30203) (Shanon Jackson)
- 548bbbe lexer: Read decimal literals longer than 511 bytes in full (#30160) (Shanon Jackson)
- 4a6f9c6 lexer: Round hex, octal and binary literals above u64::MAX (#30133) (Shanon Jackson)
- babafe1 lexer: Evaluate legacy octal literals in base 8 (#30132) (Shanon Jackson)
- 69dd396 lexer: Open JSX at a bare <T>( in tsx, as TypeScript does (#30077) (Shanon Jackson)
- 739e675 lexer: Read annotations in for and catch heads, await using and arrow return types (#30076) (Shanon Jackson)

### ⚡ Performance

- d78e3a9 lexer: Add SIMD128 JSX hyphen gluing (#30543) (Shanon Jackson)
- e93bf93 lexer: Add SIMD128 token compression (#30542) (Shanon Jackson)
- 5ec9561 lexer: Add SIMD128 keyword matching (#30541) (Shanon Jackson)
- 8879083 lexer: Add SIMD128 value post-pass and string decode check (#30540) (Shanon Jackson)
- 20cc4c6 lexer: Add SIMD128 classify (#30539) (Shanon Jackson)
- 051a4f2 lexer: Add SIMD128 comment scans (#30538) (Shanon Jackson)
- ba0446f lexer: Add SIMD128 find and bracket bits (#30537) (Shanon Jackson)
- a1b9b52 lexer: Avoid inverting whitespace mask in AVX2 `classify` (#30114) (overlookmotel)
- f0308be lexer: Reduce instructions in AVX2 `classify` (#30113) (overlookmotel)
- d7a377d lexer: Remove control char compare from Neon `classify` (#30112) (overlookmotel)
- 4028a7a lexer: Reuse splat constant in AVX2 `classify` (#30111) (overlookmotel)
- c57969e lexer: Reduce instructions and spills in `classify` (#30110) (overlookmotel)

### 📚 Documentation

- fbe5d61 lexer: List the SIMD128 implementation (#30544) (Shanon Jackson)

Full release notes: [0.161.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01610---2026-11-30)

## [0.160.0] - 2026-11-23

### 🐛 Bug Fixes

- bbc6772 lexer: Read << as a shift where TypeScript opens no type arguments (#30051) (Shanon Jackson)
- f5022f2 lexer: Read yield and await by enclosing function in modules (#29890) (Shanon Jackson)
- 168daf3 lexer: Keep async and generator scope across class members and generic async arrows (#29889) (Shanon Jackson)

Full release notes: [0.160.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01600---2026-11-23)

## [0.159.0] - 2026-11-16

### 🚀 Features

- e375dff lexer: Complete NEON support for aarch64 (#29390) (Shanon Jackson)
- 523a063 lexer: Publish lexer and SIMD crates (#29264) (Boshen)

### 🐛 Bug Fixes

- 83fb644 lexer: Combine surrogate pairs written with any escape form (#29658) (Shanon Jackson)
- 075b74f lexer: Do not drop UTF-8 validation errors in TSX type arguments (#29409) (overlookmotel)
- 59cbbbf lexer: Fix source length assertion (#29408) (overlookmotel)
- 59aed23 parser: Highlight invalid numeric separators (#29117) (camc314)

### ⚡ Performance

- 762bbcf lexer: Cut NEON lexing cost in carve, coalesce and compress (#29414) (Shanon Jackson)

### 📚 Documentation

- 306b96a lexer: Correct safety comment on `TokensView::new` (#29231) (overlookmotel)
- 44c65f0 lexer: Add comments (#29226) (overlookmotel)

