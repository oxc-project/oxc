# Changelog

All notable changes to this package will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0).

## [0.165.1] - 2026-12-28

No significant changes.

Full release notes: [0.165.1](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01651---2026-12-28)

## [0.165.0] - 2026-12-28

### 💥 BREAKING CHANGES

- 312c920 lexer: [**BREAKING**] Match JS and TS keywords with one table (#32231) (Shanon Jackson)

### ⚡ Performance

- 8d777f0 lexer: Find token starts 32 at a time on AVX2 (#32256) (Shanon Jackson)
- 95b9d84 lexer: Work out the AVX2 bitmaps 4 blocks at a time (#32232) (Shanon Jackson)
- 257c28b lexer: Parse numbers four at a time (#32137) (Shanon Jackson)
- b49f627 lexer: Fill the mask lists four masks at a time (#32134) (Shanon Jackson)
- f52ce8a lexer: Write token spans with byte shuffles (#32104) (Shanon Jackson)
- b005c09 simd: Enable BMI1 and LZCNT with AVX2 (#32094) (Shanon Jackson)

Full release notes: [0.165.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01650---2026-12-28)

## [0.164.0] - 2026-12-21

No significant changes.

Full release notes: [0.164.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01640---2026-12-21)

## [0.163.0] - 2026-12-14

No significant changes.

Full release notes: [0.163.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01630---2026-12-14)

## [0.162.0] - 2026-12-07

### 🚀 Features

- 4431e45 simd: Expose `CpuSimd` trait (#30688) (overlookmotel)
- b1abe52 simd, lexer: Introduce `Const` CPU type (#30687) (overlookmotel)
- 0dc1721 simd: Support big-endian platforms (#30626) (overlookmotel)
- af6f694 simd: `#[cpu_version]` macro wrap all functions (#30624) (overlookmotel)

### 🐛 Bug Fixes

- c782af0 simd: Apply function-level lints to `#[cpu_multiversion]` functions (#30625) (overlookmotel)
- bca10f4 simd: Const assert bounds for `Vec*` shift methods (#30623) (overlookmotel)

### 📚 Documentation

- c131793 simd: Reformat comments (#30620) (overlookmotel)

Full release notes: [0.162.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01620---2026-12-07)

## [0.161.0] - 2026-11-30

### 🚀 Features

- 847c6a4 simd: Add SIMD128-only vector methods (#30535) (Shanon Jackson)
- 706ad34 simd: Implement Vec128 and Vec256 for Simd128 (#30534) (Shanon Jackson)
- 663d7fe simd: Add Simd128 CPU feature set for wasm32 (#30532) (Shanon Jackson)
- e0a7554 simd: Add `opaque` method to `Vec128` and `Vec256` (#30108) (overlookmotel)
- 2ecf652 simd: Add `Vec128::gt_u8` and `lt_u8` methods for Neon (#30107) (overlookmotel)

### 🐛 Bug Fixes

- bac2031 simd: Make `opaque` a no-op under Miri (#30447) (overlookmotel)

Full release notes: [0.161.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01610---2026-11-30)

## [0.160.0] - 2026-11-23

No significant changes.

Full release notes: [0.160.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01600---2026-11-23)

## [0.159.0] - 2026-11-16

### 🚀 Features

- e375dff lexer: Complete NEON support for aarch64 (#29390) (Shanon Jackson)
- 523a063 lexer: Publish lexer and SIMD crates (#29264) (Boshen)

### 📚 Documentation

- 24c4b78 simd: Improve comment (#29244) (overlookmotel)
- 796255d simd: Use consistent formatting for bullet points in doc comments (#29133) (overlookmotel)

