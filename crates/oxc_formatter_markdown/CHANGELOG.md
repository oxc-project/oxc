# Changelog

All notable changes to this package will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0).

## [0.85.0] - 2026-12-28

### 🚀 Features

- b3e0130 formatter_graphql: Format comments-only files (#32487) (Yuji Sugiura)

### 🐛 Bug Fixes

- fe22095 oxfmt: Report an error when Tailwind CSS class sorting fails (#32500) (Yuji Sugiura)
- 5aba795 formatter_markdown: Bump oxc-markdown-parser to 0.0.9, and read a line such as `<->` as text (#32493) (Yuji Sugiura)
- a35fc1d formatter_markdown: Keep a code span whose content has the fence's length (#32491) (Yuji Sugiura)
- bb7065c formatter_markdown: Keep a code or math fence that its info string or content would break (#32170) (Yuji Sugiura)
- 1c2b22b formatter_markdown: Print reference labels as written (#32083) (Yuji Sugiura)
- a484fa4 formatter_markdown: Update oxc-markdown-parser to 0.0.7, and count a list's column in characters (#32079) (Yuji Sugiura)
- 5c7421d formatter_markdown: Keep blocks after an item's first list in the item (#32078) (Yuji Sugiura)

### ⚡ Performance

- 4fd04cc formatter_markdown: Format a long paragraph in linear time (#32492) (Yuji Sugiura)

## [0.84.0] - 2026-12-21

No significant changes.

## [0.83.0] - 2026-12-14

### 🚀 Features

- c80ac13 formatter: Write a host's markup in embedded JS, and print what the host masks as it wrote it (#30913) (Yuji Sugiura)

### 🐛 Bug Fixes

- e635b3b formatter_markdown: Restart line width after a hard break (#31158) (Yuji Sugiura)
- 8fd6fc2 formatter_core,formatter_htmlish,formatter_markdown,oxfmt: Take no indention on an empty line after a literal line, and resume a markdown `<script>` body's text at its column (#30941) (Yuji Sugiura)

### ⚡ Performance

- dc52081 formatter_markdown: Skip per-paragraph scans and pairing checks that cannot apply (#31049) (Yuji Sugiura)

### 📚 Documentation

- 29ef71b formatter: Put oxc's rules before Prettier and slim down FORMATTER_POLICY (#31313) (Yuji Sugiura)
- 0423d00 formatter: Trim restated code and stale facts from AGENTS.md files (#31161) (Yuji Sugiura)

## [0.82.0] - 2026-12-07

### 🚀 Features

- 09412d3 formatter_core,formatter,oxfmt: Format a part in the host's own language under `embeddedLanguageFormatting: off`, its syntax error reported (#30800) (Yuji Sugiura)

### 🐛 Bug Fixes

- 340cf93 formatter_htmlish/angular: Break as-written block parameters by their lines' summed width (#30609) (Yuji Sugiura)

### ⚡ Performance

- b995f05 formatter: Optimize `normalize_newlines` (#30807) (overlookmotel)
- 3a19e81 formatter: Do not copy source text into the arena in non-JS formatters (#30492) (overlookmotel)
- b23adae formatter_markdown: Push a text whose whitespace runs are single spaces whole (#30668) (Yuji Sugiura)

## [0.81.0] - 2026-11-30

### 🐛 Bug Fixes

- 04c1fcc formatter_core: Keep non-expanding multi-line text flat in embedded code blocks (#29939) (Yuji Sugiura)

### ⚡ Performance

- c3a141a formatter_markdown: Join adjacent words and spaces into one source slice (#28459) (Yuji Sugiura)

### 📚 Documentation

- 0f02da6 formatter_markdown: Document the width check of a multi-line definition title (#30230) (Yuji Sugiura)

## [0.80.0] - 2026-11-23

### 🐛 Bug Fixes

- 7053128 formatter_markdown: Handle empty footnote (#29735) (leaysgur)

## [0.79.0] - 2026-11-16

### 🚀 Features

- 292f216 oxfmt: Bump prettier to 3.10.1 (#29333) (leaysgur)

### 🐛 Bug Fixes

- 1905d2b formatter_markdown: Keep whitespace as written only between two CJ characters (#29170) (leaysgur)

## [0.76.0] - 2026-11-02

### ⚡ Performance

- b6f1ac9 formatter_markdown: Bump parser to 0.0.4 and skip unread work (#28713) (leaysgur)

### 📚 Documentation

- 49fbffb formatter_core: Tighten FORMATTER_POLICY (#28206) (leaysgur)

## [0.75.0] - 2026-10-27

### 🐛 Bug Fixes

- 23d23d6 formatter_markdown: Honor range ignore inside directives (#28164) (leaysgur)

### ⚡ Performance

- 7948f0b formatter_core: Shrink `FormatElement` to 16B (#28012) (leaysgur)

## [0.74.0] - 2026-10-19

### 🐛 Bug Fixes

- e236de0 formatter_tests: Skip conformance spec calls with non-literal options (#27957) (leaysgur)
- 2645d2c formatter_markdown: Treat link destinations and footnote references as opaque to code span fences (#27948) (leaysgur)
- c78e80e formatter_core: Report parse error positions relative to the BOM-headed source (#27776) (leaysgur)

### ⚡ Performance

- e5fdc9c formatter_core: Write into one element stack through a concrete `Formatter` (#27559) (leaysgur)
- 1d3ef10 formatter_core: Keep the embedded IR when nothing in it is rewritten (#27673) (leaysgur)

## [0.73.0] - 2026-10-13

### 📚 Documentation

- 37b3c48 formatter_markdown: Fix DIVERGENCES.md examples and slug to match behavior (#27358) (leaysgur)

## [0.72.0] - 2026-10-05

### 💥 BREAKING CHANGES

- e2c68b1 oxfmt: [**BREAKING**] Format `parser:markdown` files by `oxc_formatter_markdown` (#27256) (leaysgur)

### 🐛 Bug Fixes

- 71e400b formatter_markdown: Fixed remaining issues found by fuzz (#27334) (leaysgur)
- 7d0e54d formatter_markdown: Preserve line breaks around Chinese/Japanese characters in all `proseWrap` (#27331) (leaysgur)
- 2445064 formatter_markdown: Keep a preserved line break before a delimiter row that opens no table (#27278) (leaysgur)
- dd72fbf formatter_markdown: Keep container columns as spaces under `useTabs` (#27277) (leaysgur)

### ⚡ Performance

- 72f42a3 formatter_markdown: Pre-allocate the IR buffer (#27333) (leaysgur)

### 📚 Documentation

- 656b81c formatter_markdown: Record unclosed fences closing at a directive's closer (#27279) (leaysgur)
- 66545bf formatter_markdown: Record setext heading wrap divergence (#27221) (leaysgur)

## [0.71.0] - 2026-09-28

### 🚀 Features

- e0b1f9f oxfmt: Bump bundled Prettier version to 3.9.9 (#27002) (leaysgur)
- 342527d oxfmt: Bump bundled Prettier version to 3.9.8 (#26999) (leaysgur)

### 🐛 Bug Fixes

- 7bcb807 formatter_markdown: Keep blank line between HTML and nested list (#27112) (leaysgur)
- fd695f4 formatter_markdown: Fix more mismatches found in ecosystem-ci repos (#27003) (leaysgur)
- 4e77d59 formatter_markdown: Keep a math span after a kept line break from opening a block (#27001) (leaysgur)
- 584b8b0 formatter_markdown: Keep a shape line after a multi-line inline node or link title (#27000) (leaysgur)
- b939645 formatter_markdown: Keep a line break before an inline liquid tag under preserve (#26998) (leaysgur)

## [0.69.0] - 2026-09-21

### 🚀 Features

- 4356dc2 formatter_markdown: Keep frontmatter verbatim (#26779) (leaysgur)
- 7717813 formatter_markdown: Implement markdown formatter (#26434) (leaysgur)

### 🐛 Bug Fixes

- 68ed6a2 formatter_markdown: Fix real-world missmatches (#26785) (leaysgur)

### 📚 Documentation

- 11ff089 formatter_markdown: Follow updated DIVERGENCES policy (#26776) (leaysgur)

