# Changelog

All notable changes to this package will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0).

## [0.85.0] - 2026-12-28

### 🚀 Features

- b3e0130 formatter_graphql: Format comments-only files (#32487) (Yuji Sugiura)

### 🐛 Bug Fixes

- 74f2e34 formatter_graphql: Keep comments before a union member's `|` (#32084) (Yuji Sugiura)

## [0.84.0] - 2026-12-21

### 🐛 Bug Fixes

- 7c6c075 formatter_graphql: Keep escapes in string literals as written (#31596) (Yuji Sugiura)

### ⚡ Performance

- dffaa86 formatter_graphql: Adopt oxc-graphql-parser 0.0.11's span-only AST (#31597) (Yuji Sugiura)

## [0.83.0] - 2026-12-14

### 📚 Documentation

- 29ef71b formatter: Put oxc's rules before Prettier and slim down FORMATTER_POLICY (#31313) (Yuji Sugiura)
- 0423d00 formatter: Trim restated code and stale facts from AGENTS.md files (#31161) (Yuji Sugiura)

## [0.82.0] - 2026-12-07

### 🐛 Bug Fixes

- 4c16782 formatter,formatter_json,formatter_graphql: Keep LS / PS as written in verbatim text (#30907) (Yuji Sugiura)

### ⚡ Performance

- b995f05 formatter: Optimize `normalize_newlines` (#30807) (overlookmotel)
- 3a19e81 formatter: Do not copy source text into the arena in non-JS formatters (#30492) (overlookmotel)
- cc7ae61 formatter: Normalize line endings directly into the arena (#30491) (overlookmotel)

## [0.81.0] - 2026-11-30

### 🐛 Bug Fixes

- 5008f71 formatter_graphql: Print comments inside a type after it and never merge two comments (#30451) (Yuji Sugiura)
- 8797d0e formatter_graphql: Keep a comment in front of a list type outside its brackets (#30396) (Yuji Sugiura)

### ⚡ Performance

- 791327e formatter_graphql: Print verbatim names, values and strings as source slices (#28455) (Yuji Sugiura)

### 📚 Documentation

- 29f6ea9 formatter: Reclassify comment divergences under the revised placement policy (#30450) (Yuji Sugiura)
- 32fdfc1 formatter_core: Reframe comment placement as MUST meaning rules and best-effort position (#30449) (Yuji Sugiura)

## [0.80.0] - 2026-11-23

No significant changes.

## [0.79.0] - 2026-11-16

### 🚀 Features

- 21e1fc1 formatter_graphql: Support empty selection sets and braced unicode escapes (#29345) (leaysgur)
- 292f216 oxfmt: Bump prettier to 3.10.1 (#29333) (leaysgur)

## [0.78.0] - 2026-11-09

### 🐛 Bug Fixes

- 5e1e02c formatter_graphql: Allow empty document (#28898) (leaysgur)

## [0.76.0] - 2026-11-02

### ⚡ Performance

- 46f8efd formatter_graphql: Print block string lines borrowed from the source (#28701) (leaysgur)

## [0.74.0] - 2026-10-19

### 🐛 Bug Fixes

- c78e80e formatter_core: Report parse error positions relative to the BOM-headed source (#27776) (leaysgur)

### ⚡ Performance

- e5fdc9c formatter_core: Write into one element stack through a concrete `Formatter` (#27559) (leaysgur)

## [0.69.0] - 2026-09-21

### 📚 Documentation

- 97dc427 formatter_graphql: Unify DIVERGENCES reference (#26747) (leaysgur)

## [0.68.0] - 2026-09-14

### 🚀 Features

- dc45cc3 formatter_test: Test Prettier dynamic snippet tests (#26469) (leaysgur)

## [0.67.0] - 2026-09-07

### 🐛 Bug Fixes

- 3b054de formatter_graphql: Align comment printing after open `{` (#26271) (leaysgur)

### 📚 Documentation

- 4fabdcc formatter,formatter_css,formatter_graphql,formatter_yaml: Update DIVERGENCES.md (#26267) (leaysgur)

## [0.66.0] - 2026-08-31

### 📚 Documentation

- b879608 formatter,formatter_graphql,formatter_yaml: Annotate own-line comment inlining as known policy violation (#26131) (leaysgur)
- 181953b oxfmt,formatter_core,formatter,formatter_yaml,formatter_css,formatter_graphql: Extract `DIVERGENCES.md` out from `AGENTS.md` (#26121) (leaysgur)

## [0.63.0] - 2026-08-10

### 🐛 Bug Fixes

- 2eaede9 formatter_core: Unify leading-BOM handlings (#25340) (leaysgur)

## [0.62.0] - 2026-08-03

### ⚡ Performance

- b91d5a8 formatter_css,formatter_graphql,formatter_yaml,formatter_json: Pre alloc IR buffers (#25234) (leaysgur)

### 📚 Documentation

- eaa7c69 formatter_core: Extract FORMATTER_POLICY (#25233) (leaysgur)

## [0.61.0] - 2026-07-27

### 📚 Documentation

- 69126a0 formatter_css,fomatter_graphql,formatter_yaml: Update AGENTS.md (#24821) (leaysgur)

## [0.60.0] - 2026-07-20

### 🐛 Bug Fixes

- 5f76998 formatter_graphql: Keep same line comments pending across intervening tokens (#24579) (leaysgur)

## [0.58.0] - 2026-07-06

### 🚀 Features

- 0ccd8a1 formatter_graphql: Update oxc-graphql-parser 0.0.5 (#24106) (leaysgur)
- 0e5bcc9 formatter_graphql: Update oxc-graphql-parser 0.0.4 (#24039) (leaysgur)

### 🐛 Bug Fixes

- e1ece97 formatter_graphql: Break `implements` list by print-width (#23997) (leaysgur)

## [0.57.0] - 2026-06-29

### 💥 BREAKING CHANGES

- 259e0cd oxfmt,formatter_graphql: [**BREAKING**] Support draft syntax with removing prettier fallback (#23326) (leaysgur)

### 🚀 Features

- 4e66212 formatter_graphql: Implement oxc_formatter_graphql (#23317) (leaysgur)

### 🐛 Bug Fixes

- 3f355e5 formatter_graphql: Improve major prettier diffs (#23419) (leaysgur)

