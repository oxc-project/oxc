# Changelog

All notable changes to this package will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0).

## [0.165.1] - 2026-12-28

No significant changes.

Full release notes: [0.165.1](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01651---2026-12-28)

## [0.165.0] - 2026-12-28

### 🐛 Bug Fixes

- 1d02bbc jsdoc: Attach documentation to class auto-accessors (#32425) (Cameron)
- e5c175f jsdoc: Attach comments to TypeScript method and property signatures (#32388) (Cameron)

Full release notes: [0.165.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01650---2026-12-28)

## [0.164.0] - 2026-12-21

### ⚡ Performance

- 826a5bc jsdoc: Reserve one slot per JSDoc attachment point (#31816) (Cameron)

Full release notes: [0.164.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01640---2026-12-21)

## [0.163.0] - 2026-12-14

### 🐛 Bug Fixes

- bb5d3f3 linter/jsdoc: Anchor check-access, require-property, require-throws-type, require-yields-description and require-yields-type diagnostics at the JSDoc block start (#30851) (oxc-captain[bot])

Full release notes: [0.163.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01630---2026-12-14)

## [0.162.0] - 2026-12-07

### 🐛 Bug Fixes

- a9b7122 linter/jsdoc/require-param: Check rest params, TS parameter properties, and continuation-line tag names (#30849) (oxc-captain[bot])

Full release notes: [0.162.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01620---2026-12-07)

## [0.161.0] - 2026-11-30

### 💥 BREAKING CHANGES

- b7dd935 ast: [**BREAKING**] Split object methods into `ObjectMethodProperty` (#29951) (Cameron)

### 🚀 Features

- 1ca8aaa linter/jsdoc/require-template-description: Require descriptions for template tags (#30279) (Jonghyeon Ko)

Full release notes: [0.161.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01610---2026-11-30)

## [0.160.0] - 2026-11-23

No significant changes.

Full release notes: [0.160.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01600---2026-11-23)

## [0.158.0] - 2026-11-09

### 🐛 Bug Fixes

- 6303df1 jsdoc: Preserve param tags after unmatched description delimiters (#28923) (Vishal Punjabi)
- fd51bff jsdoc: Handle every line terminators as newline (#28902) (leaysgur)
- 52f3e3d jsdoc: Do not treat `@word` containing `/` as tag (#28834) (leaysgur)

## [0.155.0] - 2026-10-19

### 🐛 Bug Fixes

- a5d8184 jsdoc: Parse code spans after quotes in descriptions (#27955) (leaysgur)

## [0.152.0] - 2026-09-28

### 🐛 Bug Fixes

- 8fbddb1 formatter/jsdoc: More alignment with original plugin (#27039) (leaysgur)

## [0.143.0] - 2026-08-03

### 💥 BREAKING CHANGES

- 1bdedd1 ast: [**BREAKING**] Introduce `ExportDeclaration`, `ExportFromDeclaration` (#25095) (camc314)

## [0.138.0] - 2026-06-29

### 🐛 Bug Fixes

- 8c07cad all: Enable `disable_old_builder` Cargo feature for `oxc_ast` crate in tests (#23888) (overlookmotel)

## [0.132.0] - 2026-05-18

### ⚡ Performance

- dbbc059 jsdoc: Skip should_attach_jsdoc when no remaining comments (#22409) (Boshen)

## [0.122.0] - 2026-03-23

### 🚀 Features

- 4fec907 formatter: Add JSDoc comment formatting support (#19828) (Dunqing)

### 🐛 Bug Fixes

- 5e893d7 jsdoc: Parse tags after interval notation in descriptions (#20046) (camc314)

