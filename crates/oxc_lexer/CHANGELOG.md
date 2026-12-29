# Changelog

All notable changes to this package will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0).

## [0.165.1] - 2026-12-28

No significant changes.

Full release notes: [0.165.1](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01651---2026-12-28)

## [0.165.0] - 2026-12-28

### 💥 BREAKING CHANGES

- 312c920 lexer: [**BREAKING**] Match JS and TS keywords with one table (#32231) (Shanon Jackson)
- cbb8e3f lexer: [**BREAKING**] Use one-character punctuators as their own kinds (#32125) (Shanon Jackson)

### 🚀 Features

- 488c5a4 lexer: Support big endian (#32237) (Shanon Jackson)

### 🐛 Bug Fixes

- 6b53903 lexer: Split operator runs that start with >>>= (#32225) (Shanon Jackson)
- 1fba357 lexer: Split >> after a number that ends in the next batch (#32093) (Shanon Jackson)

### ⚡ Performance

- 8d777f0 lexer: Find token starts 32 at a time on AVX2 (#32256) (Shanon Jackson)
- d5e0327 lexer: Lex JSX attributes in one window (#32234) (Shanon Jackson)
- 48a2d26 lexer: Parse short numbers without a branch for each (#32233) (Shanon Jackson)
- 95b9d84 lexer: Work out the AVX2 bitmaps 4 blocks at a time (#32232) (Shanon Jackson)
- bec5f73 lexer: Record comments with fewer branches (#32230) (Shanon Jackson)
- b5cd42e lexer: Keep the opener cursor in registers (#32228) (Shanon Jackson)
- c376554 lexer: Reset the walks and the JSX stops only when needed (#32227) (Shanon Jackson)
- 3e68a81 lexer: Set up the bitmaps once per file (#32226) (Shanon Jackson)
- ca1515b lexer: Check non-ASCII characters in one pass (#32177) (Shanon Jackson)
- 66435cf lexer: Look up whole operator runs in one table (#32176) (Shanon Jackson)
- 59cc42c lexer: Lex short template segments and substitutions at once (#32175) (Shanon Jackson)
- b8cddea lexer: Keep the bracket bitmap between sources (#32140) (Shanon Jackson)
- 5ac55bf lexer: Write 16 staged tokens at a time on AVX2 (#32139) (Shanon Jackson)
- cae36ed lexer: Stage tokens with fewer instructions (#32138) (Shanon Jackson)
- 257c28b lexer: Parse numbers four at a time (#32137) (Shanon Jackson)
- 74c8b04 lexer: Settle >> in type parameters without a walk (#32136) (Shanon Jackson)
- 2c3b43b lexer: Do not prefetch in coalesce (#32135) (Shanon Jackson)
- b49f627 lexer: Fill the mask lists four masks at a time (#32134) (Shanon Jackson)
- 57ffe15 lexer: Cook strings a window at a time (#32133) (Shanon Jackson)
- 563a3dd lexer: Inline recording a comment (#32132) (Shanon Jackson)
- d3daaab lexer: Guess that the next opener closes a string (#32131) (Shanon Jackson)
- e169d70 lexer: Record non-ASCII characters a block at a time (#32130) (Shanon Jackson)
- 837cb5d lexer: Only trim comments that start with Unicode whitespace (#32129) (Shanon Jackson)
- ea14ed7 lexer: Only visit blocks with misc bytes in misc_pre (#32128) (Shanon Jackson)
- 4fa9545 lexer: Keep digits and dots in one bitmap (#32127) (Shanon Jackson)
- c830d5b lexer: Classify with flipped lookup tables on AVX2 (#32126) (Shanon Jackson)
- 9ced872 lexer: Keep the bitmaps apart in the L1 cache (#32114) (Shanon Jackson)
- 3e835b5 lexer: Cut the fixed cost of a lex (#32109) (Shanon Jackson)
- 822bc45 lexer: Go between JSX carve modes with plain branches (#32108) (Shanon Jackson)
- 2458313 lexer: Look up hex digits in a table (#32107) (Shanon Jackson)
- 3d9a174 lexer: Lex and parse numbers with fewer branches (#32106) (Shanon Jackson)
- 9335458 lexer: Look for newlines and licenses after scanning a comment (#32105) (Shanon Jackson)
- f52ce8a lexer: Write token spans with byte shuffles (#32104) (Shanon Jackson)
- f8cdfc4 lexer: Parse short decimal numbers as one word (#32103) (Shanon Jackson)
- d7d5adc lexer: Work out what to coalesce for 64 blocks at a time (#32102) (Shanon Jackson)
- 2ebcf9c lexer: Find the stops of the JSX carve in bitmaps (#32101) (Shanon Jackson)
- 1ea04d5 lexer: Find literal and comment openers in a bitmap (#32100) (Shanon Jackson)
- 04722d5 lexer: Classify a byte with one lookup without SIMD (#32099) (Shanon Jackson)
- 80ef13f lexer: Lex comments with fewer branches (#32098) (Shanon Jackson)
- dfc1bb9 lexer: Find the bytes of a set with one table lookup (#32097) (Shanon Jackson)
- d1f7c17 lexer: Skip UTF-8 continuation bytes in misc_pre (#32096) (Shanon Jackson)
- 1124dae lexer: Build the bracket bitmap with SIMD in context walks (#32095) (Shanon Jackson)
- dc562c9 lexer: Use `Vec256::is_zero` to check for any match (#28838) (overlookmotel)
- e9b22f1 lexer: Allocate all scratch space in a single aligned allocation (#31687) (overlookmotel)

Full release notes: [0.165.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01650---2026-12-28)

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

