# Changelog

All notable changes to this package will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0).

## [0.85.0] - 2026-12-28

### 🐛 Bug Fixes

- fe22095 oxfmt: Report an error when Tailwind CSS class sorting fails (#32500) (Yuji Sugiura)
- 806de83 formatter: Make comment formatting consistent and idempotent, part 6 (#32167) (Yuji Sugiura)
- 5936a15 formatter: Make comment formatting consistent and idempotent, part 5 (#32116) (Yuji Sugiura)
- da2f7e6 formatter: Make comment formatting consistent and idempotent, part 2 (#31956) (Yuji Sugiura)
- bacb478 formatter: Make comment formatting consistent and idempotent, part 1 (#31828) (Yuji Sugiura)
- a484fa4 formatter_markdown: Update oxc-markdown-parser to 0.0.7, and count a list's column in characters (#32079) (Yuji Sugiura)

### ⚡ Performance

- 74f92c9 formatter_core: Match each element once in `will_break` (#32478) (Yuji Sugiura)

## [0.84.0] - 2026-12-21

### 💥 BREAKING CHANGES

- d970b18 oxfmt: [**BREAKING**] Format `.svelte` natively (#31593) (Yuji Sugiura)

### 🚀 Features

- 6a0d770 formatter_htmlish: Support `.svelte` files (#31592) (Yuji Sugiura)

### 🐛 Bug Fixes

- 7e9cf04 formatter_core: Allow a form feed in a JSX word's text without whitespace (#31604) (Yuji Sugiura)

### ⚡ Performance

- 6cc4844 formatter_core: Print a flat group with a summary without deciding element by element (#31066) (Yuji Sugiura)
- 62ac508 formatter_core: Propagate group expansion lazily in the printer, and skip flat groups by their summary in fits (#31065) (Yuji Sugiura)

## [0.83.0] - 2026-12-14

### 🚀 Features

- 2d89f54 formatter/htmlish: Print a part its compiler rejects as written, Astro's too (#31106) (Yuji Sugiura)
- c80ac13 formatter: Write a host's markup in embedded JS, and print what the host masks as it wrote it (#30913) (Yuji Sugiura)

### 🐛 Bug Fixes

- 61686aa formatter_htmlish,oxfmt: Fail the format on JS errors in Astro `{}` (#31304) (Yuji Sugiura)
- 19123e2 formatter_core,formatter: Keep the escape of a `${` split across embedded texts (#31296) (Yuji Sugiura)
- 8fd6fc2 formatter_core,formatter_htmlish,formatter_markdown,oxfmt: Take no indention on an empty line after a literal line, and resume a markdown `<script>` body's text at its column (#30941) (Yuji Sugiura)
- f549b31 formatter_core,formatter: Resolve host IR spliced into an embedded child against the host's roots (#30940) (Yuji Sugiura)

### ⚡ Performance

- 9649180 formatter: Avoid interning type arguments in `speculate_will_break` (#31233) (Cameron)

### 📚 Documentation

- 29ef71b formatter: Put oxc's rules before Prettier and slim down FORMATTER_POLICY (#31313) (Yuji Sugiura)
- 0423d00 formatter: Trim restated code and stale facts from AGENTS.md files (#31161) (Yuji Sugiura)

## [0.82.0] - 2026-12-07

### 🚀 Features

- 09412d3 formatter_core,formatter,oxfmt: Format a part in the host's own language under `embeddedLanguageFormatting: off`, its syntax error reported (#30800) (Yuji Sugiura)
- 5865752 formatter,formatter_htmlish/angular: Print every pipe expr in `oxc_formatter` (#30712) (Yuji Sugiura)

### 🐛 Bug Fixes

- 340cf93 formatter_htmlish/angular: Break as-written block parameters by their lines' summed width (#30609) (Yuji Sugiura)

### ⚡ Performance

- b995f05 formatter: Optimize `normalize_newlines` (#30807) (overlookmotel)
- 3a19e81 formatter: Do not copy source text into the arena in non-JS formatters (#30492) (overlookmotel)
- cc7ae61 formatter: Normalize line endings directly into the arena (#30491) (overlookmotel)

### 📚 Documentation

- 3d66b08 formatter_core: Note that a group without lines still clears a pending re-measure (#30719) (Yuji Sugiura)
- 8471e04 formatter_core: Note past attempts to fold `propagate_expand` into the IR builder (#30667) (Yuji Sugiura)

## [0.81.0] - 2026-11-30

### 🚀 Features

- c1a8f99 formatter_core: Add `empty_line().without_expand_parent()` (#30144) (Yuji Sugiura)

### 🐛 Bug Fixes

- 48d0f88 formatter_core: Keep `without_expand_parent()` on texts `map_text_in_ir` rewrites (#30226) (Yuji Sugiura)
- e7ed925 formatter_htmlish: Respect html-in-js placeholders in `<script type="text/html">` (#29936) (Yuji Sugiura)
- c935a1c formatter: Resume newlines in md-in-js (#30146) (Yuji Sugiura)
- 04c1fcc formatter_core: Keep non-expanding multi-line text flat in embedded code blocks (#29939) (Yuji Sugiura)

### ⚡ Performance

- 11baabc formatter_htmlish: Print tags as written as source slices (#30317) (Yuji Sugiura)
- 5a04c3e formatter: Check first characters only once in `split_bom` (#30461) (overlookmotel)
- 1a7d2f8 formatter_core: Measure and print single-leaf fill entries without walking them (#28454) (Yuji Sugiura)

### 📚 Documentation

- 32fdfc1 formatter_core: Reframe comment placement as MUST meaning rules and best-effort position (#30449) (Yuji Sugiura)
- ce03f24 formatter_css: Refer to divergences in the policy form and note the prelude comment flush (#30246) (Yuji Sugiura)
- af67db1 oxfmt: Note current limitation multiline content in xxx-in-markdown (#29929) (Yuji Sugiura)

## [0.80.0] - 2026-11-23

No significant changes.

## [0.79.0] - 2026-11-16

### 🐛 Bug Fixes

- 1905d2b formatter_markdown: Keep whitespace as written only between two CJ characters (#29170) (leaysgur)

## [0.76.0] - 2026-11-02

### 💥 BREAKING CHANGES

- 296623d oxfmt: [**BREAKING**] Format `parser:html` files by `oxc_formatter_htmlish` (#28273) (Yuji Sugiura)

### ⚡ Performance

- e9392c8 formatter_core: Search line terminators with memchr (#28699) (leaysgur)

### 📚 Documentation

- 6586050 formatter_core: Document tab width in text width policy (#28393) (leaysgur)
- 49fbffb formatter_core: Tighten FORMATTER_POLICY (#28206) (leaysgur)

## [0.75.0] - 2026-10-27

### 🐛 Bug Fixes

- 5f1fd3d formatter: Measure width heuristics by display width (#28098) (leaysgur)
- 999496e formatter: Measure a short key by its display width (#28026) (vidigoat)
- eb1d9f9 formatter_core: Count a flat `line` space in `fits` only when text follows (#27987) (leaysgur)

### ⚡ Performance

- 1ed93af data_structures: Copy short strings without a memcpy call (#27953) (leaysgur)
- 7948f0b formatter_core: Shrink `FormatElement` to 16B (#28012) (leaysgur)

### 📚 Documentation

- db55461 formatter_core: Document text width divergence (#28095) (leaysgur)

## [0.74.0] - 2026-10-19

### 🐛 Bug Fixes

- 529b057 formatter_core: Keep front matter verbatim when body starts with indented delimiter (#27946) (leaysgur)
- a64677e formatter: Print JSDoc embedded snippets with LF (#27821) (leaysgur)
- 5b2acb0 formatter_core: Report error position releative to CRLF source (#27777) (leaysgur)
- c78e80e formatter_core: Report parse error positions relative to the BOM-headed source (#27776) (leaysgur)
- d2bea21 formatter: Glue comments to an opener in empty for-head slots and array holes (#27737) (leaysgur)

### ⚡ Performance

- e5fdc9c formatter_core: Write into one element stack through a concrete `Formatter` (#27559) (leaysgur)
- 1c393c0 formatter_core: Skip scanning texts with nothing to rewrite (#27561) (leaysgur)
- 1d3ef10 formatter_core: Keep the embedded IR when nothing in it is rewritten (#27673) (leaysgur)

## [0.73.0] - 2026-10-13

### 🐛 Bug Fixes

- 372849e formatter: Fix crash on css-in-js comment containing interpolation (#27638) (leaysgur)
- d730fdd formatter_core: Leave blank frontmatter without dispatcher (#27359) (leaysgur)

## [0.72.0] - 2026-10-05

### 💥 BREAKING CHANGES

- e2c68b1 oxfmt: [**BREAKING**] Format `parser:markdown` files by `oxc_formatter_markdown` (#27256) (leaysgur)

### 🐛 Bug Fixes

- dd72fbf formatter_markdown: Keep container columns as spaces under `useTabs` (#27277) (leaysgur)
- c2de02b formatter: Decide embedded template layout from AST, not source shape (#27218) (leaysgur)
- 36e14df formatter: Keep comments between callee and its opener on the callee side (#27172) (leaysgur)

### ⚡ Performance

- cea47e3 formatter_core: Avoid exponential `will_break` check on nested interned (#27211) (leaysgur)

## [0.69.0] - 2026-09-21

### 🚀 Features

- 7717813 formatter_markdown: Implement markdown formatter (#26434) (leaysgur)

### 📚 Documentation

- e012542 formatter_core: Add note for blanked front matter (#26786) (leaysgur)
- 11ff089 formatter_markdown: Follow updated DIVERGENCES policy (#26776) (leaysgur)
- 0c16983 formatter_core: Clean up FORMATTER_POLICY (#26745) (leaysgur)

## [0.68.0] - 2026-09-14

### 🚀 Features

- 586f27a formatter_core: Add `prefix_align` builder and `Tag::(Start|End)Prefix` (#26520) (leaysgur)

### 🐛 Bug Fixes

- dea2ba0 formatter_core: Do not panic with align(0) (#26468) (leaysgur)

### 📚 Documentation

- 66fda4f formatter: Update AGENTS.md comment handling (#26551) (leaysgur)

## [0.67.0] - 2026-09-07

### 💥 BREAKING CHANGES

- 2c9a947 parser: [**BREAKING**] Reduce `MAX_LEN` to 256 bytes below `u32::MAX` (#26352) (overlookmotel)

### 🐛 Bug Fixes

- 104061b formatter: Keep JSDoc cast parens with a comment inside them (#26374) (leaysgur)
- 172ddb6 formatter_css: Keep a same-line line comment on its line (#26321) (leaysgur)
- 534a0fe formatter_css: Keep a line comment on its comma's line (#26319) (leaysgur)
- 2028896 formatter_css: Preserve comments around SCSS/Less variable values (#26276) (leaysgur)
- 3b054de formatter_graphql: Align comment printing after open `{` (#26271) (leaysgur)

### 📚 Documentation

- 32084d4 formatter_core: Clarify printer hard_line compression (#26312) (leaysgur)
- 26a1fa4 formatter_core: Refine FORMATTER_POLICY (#26266) (leaysgur)

## [0.66.0] - 2026-08-31

### 📚 Documentation

- 181953b oxfmt,formatter_core,formatter,formatter_yaml,formatter_css,formatter_graphql: Extract `DIVERGENCES.md` out from `AGENTS.md` (#26121) (leaysgur)
- a67cb9d formatter,formatter_core: Document comment moving policy (#26075) (leaysgur)
- fc175b0 formatter_core: Clarify idempotency test infra (#26069) (leaysgur)

## [0.63.0] - 2026-08-10

### 🚀 Features

- fd02a89 oxfmt: Dispatch yaml-in-css(frontmatter) to `oxc_formatter_yaml` (#25336) (leaysgur)
- ab12665 formatter_core: Add `hardlineWithoutBreakParent` equivalent IR (#25273) (leaysgur)

### 🐛 Bug Fixes

- ab52a59 formatter: Format xxx-in-js inside JSDoc js fence (#25414) (leaysgur)
- 1a2c64a formatter,oxfmt: Apply effective print width for JSDoc fence (#25413) (leaysgur)
- 2eaede9 formatter_core: Unify leading-BOM handlings (#25340) (leaysgur)
- c29b587 formatter_core: Measure decided-flat fill separator as flat during group re-measure (#25276) (leaysgur)

### 📚 Documentation

- 6eae5c9 formatter,oxfmt: Record embed-layer decisions in place (#25422) (leaysgur)

## [0.62.0] - 2026-08-03

### 🐛 Bug Fixes

- f56009a oxfmt: Correct prose about comment width in fits measurement (#25054) (leaysgur)

### 📚 Documentation

- eaa7c69 formatter_core: Extract FORMATTER_POLICY (#25233) (leaysgur)

## [0.61.0] - 2026-07-27

### ⚡ Performance

- bb73b23 formatter_core: Bound the thread-local scratch cache (#24793) (leaysgur)
- a5f7b15 formatter: Stage assignment-like left hand side on the heap (#24613) (leaysgur)
- 94de05f formatter: Accumulate JSX child-list builders on the heap (#24585) (leaysgur)
- 7810e8a formatter_core: Share one thread-cached scratch vector across staging buffers (#24583) (leaysgur)
- c191f51 formatter_core: Stage IR buffers on the heap to reduce arena memory (#24582) (leaysgur)

## [0.59.0] - 2026-07-13

### 🚀 Features

- a9a5cd6 formatter_core: Expose `SourceText::as_str()` (#24281) (leaysgur)

### ⚡ Performance

- eeb1913 formatter_core: Avoid per-call `Vec` work-stack in soft-line removal (#23775) (Marius Schulz)

## [0.58.0] - 2026-07-06

### 🚀 Features

- 89ec3d9 formatter_core: Add literal line and root indention primitives (#24051) (leaysgur)
- 213a96b formatter_core: Add no-expand-parent for multiline text (#24050) (leaysgur)

### ⚡ Performance

- 468e1e3 formatter_core: Make printer queues cursor-based (#24098) (Boshen)
- c59f2fe rust: Return impl ExactSizeIterator from slice-backed accessors (#24144) (Boshen)
- c292fb2 formatter: Inline fits element dispatcher (#23982) (camc314)

## [0.57.0] - 2026-06-29

### ⚡ Performance

- 4ddcba0 formatter_core: Add printable-ASCII fast path to TextWidth (#23913) (Lawrence Lin)

### 📚 Documentation

- b4d0dc9 oxfmt,formatter,formatter_css,formatter_core: Update AGENTS.md (#23814) (leaysgur)

## [0.56.0] - 2026-06-22

### 💥 BREAKING CHANGES

- 36009dd allocator: [**BREAKING**] `GetAllocator::allocator` take `&self` (#23676) (overlookmotel)

## [0.54.0] - 2026-06-08

### 🚀 Features

- 27a6db8 formatter_json: Implement jsonc variant (#22912) (leaysgur)

### 🐛 Bug Fixes

- 01e0871 formatter,formatter_json: Handle PS/LS as line terminator (#22978) (leaysgur)

## [0.53.0] - 2026-06-01

### 📚 Documentation

- 845f393 oxfmt,formatter,formatter_json,formatter_core: Add/update AGENTS.md (#22873) (leaysgur)

