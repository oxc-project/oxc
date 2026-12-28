# Changelog

All notable changes to this package will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0).

## [0.165.1] - 2026-12-28

No significant changes.

Full release notes: [0.165.1](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01651---2026-12-28)

## [0.165.0] - 2026-12-28

### ⚡ Performance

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
- 20fe910 simd: Prevent excessive inlining of generic code on WASM without SIMD (#30622) (overlookmotel)

### 📚 Documentation

- c131793 simd: Reformat comments (#30620) (overlookmotel)
- d7aa01d simd: Clarify docs around WASM (#30630) (overlookmotel)

Full release notes: [0.162.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01620---2026-12-07)

## [0.161.0] - 2026-11-30

### 🚀 Features

- 663d7fe simd: Add Simd128 CPU feature set for wasm32 (#30532) (Shanon Jackson)

Full release notes: [0.161.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01610---2026-11-30)

## [0.160.0] - 2026-11-23

No significant changes.

Full release notes: [0.160.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01600---2026-11-23)

## [0.159.0] - 2026-11-16

### 🚀 Features

- 523a063 lexer: Publish lexer and SIMD crates (#29264) (Boshen)

