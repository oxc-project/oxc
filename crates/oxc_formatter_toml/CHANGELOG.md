# Changelog

All notable changes to this package will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0).

## [0.85.0] - 2026-12-28

### 🚀 Features

- 5f3c3f7 formatter_toml: Prefer double quotes for strings (#32243) (Yuji Sugiura)

## [0.84.0] - 2026-12-21

No significant changes.

## [0.83.0] - 2026-12-14

### 📚 Documentation

- 0423d00 formatter: Trim restated code and stale facts from AGENTS.md files (#31161) (Yuji Sugiura)

## [0.82.0] - 2026-12-07

### ⚡ Performance

- b995f05 formatter: Optimize `normalize_newlines` (#30807) (overlookmotel)
- 3a19e81 formatter: Do not copy source text into the arena in non-JS formatters (#30492) (overlookmotel)
- cc7ae61 formatter: Normalize line endings directly into the arena (#30491) (overlookmotel)

## [0.81.0] - 2026-11-30

### 💥 BREAKING CHANGES

- c9ff940 formatter_toml: [**BREAKING**] Rework `oxc_formatter_toml` based on `oxc-toml/parser` (#29928) (Yuji Sugiura)

### 🐛 Bug Fixes

- c7f6275 formatter_yaml,formatter_toml: Keep a blank line in a broken group without expanding it (#30145) (Yuji Sugiura)
- 105c2da formatter_toml: Expand an array holding a multi-line string, as in JS and YAML (#29940) (Yuji Sugiura)
- 04c1fcc formatter_core: Keep non-expanding multi-line text flat in embedded code blocks (#29939) (Yuji Sugiura)

## [0.80.0] - 2026-11-23

No significant changes.

## [0.78.0] - 2026-11-09

### 🐛 Bug Fixes

- 2f80765 formatter_toml: Format whitespace-only document to empty (#28899) (leaysgur)

## [0.74.0] - 2026-10-19

### 🐛 Bug Fixes

- c78e80e formatter_core: Report parse error positions relative to the BOM-headed source (#27776) (leaysgur)
- 3a980c9 formatter_toml: Handle BOM like other languages (#27775) (leaysgur)

## [0.73.0] - 2026-10-13

### 💥 BREAKING CHANGES

- c2e6d5f formatter_toml: [**BREAKING**] Add `oxc_formatter_toml` crate wrapping `oxc-toml` (#27365) (leaysgur)

