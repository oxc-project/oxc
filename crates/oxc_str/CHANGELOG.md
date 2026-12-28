# Changelog

All notable changes to this package will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0).

## [0.165.1] - 2026-12-28

No significant changes.

Full release notes: [0.165.1](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01651---2026-12-28)

## [0.165.0] - 2026-12-28

### ⚡ Performance

- 56046f9 str: Count UTF-16 code units with a 32-bit accumulator (#32271) (Cameron)

Full release notes: [0.165.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01650---2026-12-28)

## [0.164.0] - 2026-12-21

### 💥 BREAKING CHANGES

- 9bb753c allocator: [**BREAKING**] Size AST clones up front, sharing the source text (#30686) (Jerry Zhao)

### 🚀 Features

- 09fe1a2 str: Support borrowed `Ident` lookups across lifetimes (#31581) (Cameron)

### ⚡ Performance

- 6322873 str: `JSStr` store length and flags packed in a `u64` (#31451) (overlookmotel)

Full release notes: [0.164.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01640---2026-12-21)

## [0.163.0] - 2026-12-14

No significant changes.

Full release notes: [0.163.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01630---2026-12-14)

## [0.162.0] - 2026-12-07

No significant changes.

Full release notes: [0.162.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01620---2026-12-07)

## [0.161.0] - 2026-11-30

No significant changes.

Full release notes: [0.161.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01610---2026-11-30)

## [0.160.0] - 2026-11-23

No significant changes.

Full release notes: [0.160.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01600---2026-11-23)

## [0.159.0] - 2026-11-16

### ⚡ Performance

- c49e1bd str: Hash identifiers without branching on length (#29397) (Boshen)

## [0.157.0] - 2026-11-02

### ⚡ Performance

- 2683225 str: `static_ident!` and `static_str!` macros guarantee const evaluation (#28340) (overlookmotel)

## [0.156.0] - 2026-10-27

### 💥 BREAKING CHANGES

- cf8296f ecmascript: [**BREAKING**] Fold surrogate strings with JSStr constants (#27098) (Dunqing)

## [0.155.0] - 2026-10-19

### 💥 BREAKING CHANGES

- c7d229b transformer: [**BREAKING**] Decode JSX entities to lone surrogates (#26712) (Dunqing)
- e3c1b11 ast: [**BREAKING**] Preserve lone surrogates in static property names (#27095) (Dunqing)
- a0a987c ast: [**BREAKING**] Preserve lone surrogates in static member names (#26677) (Dunqing)

### 🐛 Bug Fixes

- 7c47246 linter: Check module specifiers and string values that contain lone surrogates (#26717) (Dunqing)
- 782ab6e linter: Search string values without UTF-8 conversion (#26716) (Dunqing)

## [0.152.0] - 2026-09-28

### 🚀 Features

- 02331c8 str: Add `JSStr`, `JSChar` and `JSStrBuilder` types (#26435) (Dunqing)

### 🐛 Bug Fixes

- c55b35d str: Correct clippy reason (#27013) (overlookmotel)

### 📚 Documentation

- dfa6cf9 str: Reformat and simplify comments (#27011) (overlookmotel)

## [0.149.0] - 2026-09-07

### 🚀 Features

- 32bdc5b allocator: Construct `ArenaHashSet` with any `Default` hasher (#26372) (Dunqing)

## [0.142.0] - 2026-07-27

### 🚀 Features

- 9107e74 str: Add `static_str!` macro (#24887) (overlookmotel)

### 🐛 Bug Fixes

- e7d5c78 str: Fix hygiene of `format_ident!` and `format_str!` macros (#24886) (overlookmotel)

## [0.141.0] - 2026-07-20

### 🚀 Features

- 2b097c4 str: Export `Str` as `ArenaStr` (#24604) (overlookmotel)
- 3d22307 parser: Add `ParseOptions::enable_ident_hashes` (#24491) (Boshen)

### ⚡ Performance

- ba65790 semantic, allocator: Branchless `clone_in` for semantic IDs (#24564) (overlookmotel)

## [0.138.0] - 2026-06-29

### 💥 BREAKING CHANGES

- 88f4455 str: [**BREAKING**] `Str` and `Ident` methods take `&GetAllocator` (#23781) (overlookmotel)

### 🚀 Features

- 2580eda str: Add `Str::from_str_in` and `Ident::from_str_in` methods (#23767) (overlookmotel)

## [0.125.0] - 2026-04-13

### 💥 BREAKING CHANGES

- 36cdc31 str: [**BREAKING**] Remove identity `FromIn` impl for `Ident` (#21251) (overlookmotel)
- c4aedfa str: [**BREAKING**] Add `static_ident!` macro (#21245) (overlookmotel)

### 🐛 Bug Fixes

- 04b3c2f str: Fix unsound casting const pointers to mut pointers (#21242) (overlookmotel)
- ceadf6c str: Make `Ident::from_raw` an unsafe function (#21241) (overlookmotel)

### 📚 Documentation

- 01bc269 str: Reformat `Ident` doc comments (#21240) (overlookmotel)

## [0.114.0] - 2026-02-16

### 📚 Documentation

- 569aa61 rust: Add missing rustdocs and remove missing_docs lint attrs (#19306) (Boshen)

## [0.113.0] - 2026-02-10

### ⚡ Performance

- ed8c054 oxc_str: Add precomputed hash to Ident for fast HashMap lookups (#19143) (Boshen)

