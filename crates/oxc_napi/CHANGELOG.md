# Changelog

All notable changes to this package will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0).

## [0.165.1] - 2026-12-28

No significant changes.

Full release notes: [0.165.1](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01651---2026-12-28)

## [0.165.0] - 2026-12-28

No significant changes.

Full release notes: [0.165.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01650---2026-12-28)

## [0.164.0] - 2026-12-21

### 🚀 Features

- e4bc240 allocator: Fixed-size allocators never allocate at very start of block (#31445) (overlookmotel)
- 560afe3 parser: Align `Source`'s contents on 64 (#31369) (overlookmotel)

### 🐛 Bug Fixes

- 135d95b napi: Accept a RegExp from another realm (#31424) (Dunqing)

Full release notes: [0.164.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01640---2026-12-21)

## [0.163.0] - 2026-12-14

### 💥 BREAKING CHANGES

- 147b401 allocator: [**BREAKING**] Release fixed-size blocks in `Arena`'s drop (#31074) (overlookmotel)

### 🚀 Features

- b963584 allocator, napi/parser, oxlint/plugins: Fixed-size allocators use `mmap` on Linux (#31150) (overlookmotel)

### 🐛 Bug Fixes

- d5d6a69 linter/plugins: Create buffers for JS plugins without NAPI-RS `Uint8Array` (#31168) (overlookmotel)
- 782bd2c napi/parser, linter/plugins: `rawTransferSupported` return false for Electron (#31077) (overlookmotel)
- 3648ea7 napi/parser, linter/plugins: Create raw transfer buffers on Rust side (#30892) (overlookmotel)

### ⚡ Performance

- 26c7696 linter/plugins: Send `ArrayBuffer` to JS instead of `Uint8Array` (#31170) (overlookmotel)
- 3979c0e napi/parser, linter/plugins: Use `ArrayBuffer` for passing buffer to Rust in raw transfer (#30893) (overlookmotel)
- 0e9514b napi/parser, linter/plugins: Receive raw transfer buffer via `RawTransferBuffer` (#30891) (overlookmotel)

Full release notes: [0.163.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01630---2026-12-14)

## [0.162.0] - 2026-12-07

### 🚀 Features

- b872ffa napi: Expose structured diagnostic codes (#30564) (Boshen)

Full release notes: [0.162.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01620---2026-12-07)

## [0.161.0] - 2026-11-30

No significant changes.

Full release notes: [0.161.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01610---2026-11-30)

## [0.160.0] - 2026-11-23

### 💥 BREAKING CHANGES

- 8c2abc4 diagnostics: [**BREAKING**] Implement `SourceCode` for `&T` (#29852) (overlookmotel)
- 2bc8e89 diagnostics: [**BREAKING**] `NamedSource` support `&str` as name (#29851) (overlookmotel)

### ⚡ Performance

- 892f086 various: Avoid copying source text in `OxcDiagnostic::render_with_source_code` callers (#29850) (overlookmotel)

Full release notes: [0.160.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01600---2026-11-23)

## [0.152.0] - 2026-09-28

### 🐛 Bug Fixes

- 5186328 parser: Handle HTML comment values (#22933) (Boshen)

## [0.138.0] - 2026-06-29

### 🐛 Bug Fixes

- 8c07cad all: Enable `disable_old_builder` Cargo feature for `oxc_ast` crate in tests (#23888) (overlookmotel)

## [0.136.0] - 2026-06-15

### ⚡ Performance

- da1a6c6 diagnostics: Migrate to allocation-optimized oxc-miette (#23094) (Boshen)

## [0.117.0] - 2026-03-09

### ⚡ Performance

- 4ea8f9a napi: Remove `napi_build::setup()` from `oxc_napi` to avoid redundant rebuilds (#20094) (Boshen)

## [0.109.0] - 2026-01-19

### 🚀 Features

- 6e8fa80 napi/parser, napi/transform: Accept `sourceType: "commonjs"` (#18197) (overlookmotel)
- 66b8c02 parser: Implement unambiguous module parsing for JS/TS files (#18124) (Boshen)

## [0.103.0] - 2025-12-15

### 💥 BREAKING CHANGES

- 320c09f ast, parser, linter, codegen, formatter: [**BREAKING**] Rename `CommentKind::Block` to `CommentKind::SinglelineBlock` (#16501) (Dunqing)

### 🚀 Features

- 30a9076 ast, parser, codegen: Add `CommentKind::MultilineBlock` (#16479) (Dunqing)

## [0.102.0] - 2025-12-08

### 💥 BREAKING CHANGES

- 083fea9 napi/parser: [**BREAKING**] Represent empty optional fields on JS side as `null` (#16411) (overlookmotel)






## [0.91.0] - 2025-09-22

### 💼 Other

- fb347da crates: V0.91.0 (#13961) (Boshen)
















## [0.80.0] - 2025-08-03

### 📚 Documentation

- de1de35 rust: Add comprehensive README.md documentation for all Rust crates (#12706) (Copilot)








## [0.77.0] - 2025-07-12

### 🚀 Features

- 407429a napi/parser,napi/transform: Accept `lang=dts` (#12154) (Boshen)









# Changelog

All notable changes to this package will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/), and this project does not adhere to [Semantic Versioning](https://semver.org/spec/v2.0.0.html) until v1.0.0.

## [0.70.0] - 2025-05-15

### Bug Fixes

- 635aa96 napi: Computed final source type from `lang` then `sourceType` (#11060) (Boshen)

## [0.68.0] - 2025-05-03

### Refactor

- 06fde2a ast/estree: `convert_utf8_to_utf16` take `&mut` slice of errors, not `&mut Vec` (#10672) (overlookmotel)

## [0.61.0] - 2025-03-20

### Features

- 2cedfe4 napi: Add codeframe to napi error (#9893) (Boshen)

### Refactor

- 961b95d napi: Move common code to `oxc_napi` (#9875) (Boshen)

## [0.50.0] - 2025-02-12

### Bug Fixes

- ad93ece oxc_napi: Add napi build.rs (#9038) (LongYinan)

## [0.49.0] - 2025-02-10

### Styling

- a4a8e7d all: Replace `#[allow]` with `#[expect]` (#8930) (overlookmotel)

## [0.42.0] - 2024-12-18

### Refactor

- 3858221 global: Sort imports (#7883) (overlookmotel)

### Styling

- 7fb9d47 rust: `cargo +nightly fmt` (#7877) (Boshen)

## [0.40.1] - 2024-12-10

### Bug Fixes

- 18d0ce3 napi: Rename `Error` to `OxcError` to avoid name collision (#7780) (Boshen)

## [0.40.0] - 2024-12-10

### Features

- 85eec3c napi/transform,napi/parser: Return structured error object (#7724) (Boshen)

