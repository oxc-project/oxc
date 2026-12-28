# Changelog

All notable changes to this package will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0).

## [0.85.0] - 2026-12-28

### 🚀 Features

- b3e0130 formatter_graphql: Format comments-only files (#32487) (Yuji Sugiura)
- 15323fa oxfmt: List files newly formatted without plugins in `--migrate prettier` (#32477) (Yuji Sugiura)
- 7ae9640 oxfmt: Format `.jsonld` files as JSON (#32155) (Studnicky)

### 🐛 Bug Fixes

- fe22095 oxfmt: Report an error when Tailwind CSS class sorting fails (#32500) (Yuji Sugiura)
- 45329af oxfmt: Migrate global bracketSameLine in --migrate biome (#32258) (Clean)
- e2ac7fb formatter: Break a long cast inside its parens as the callee of `new` (#32249) (Yuji Sugiura)
- 804218c formatter: Prevent comments from breaking code or getting lost around parens, `static` and statement heads (#32248) (Yuji Sugiura)
- d766a69 formatter: Add parens to a variable named `await` or `yield` before `as`, `in` or `of` (#32246) (Yuji Sugiura)
- 806de83 formatter: Make comment formatting consistent and idempotent, part 6 (#32167) (Yuji Sugiura)
- 5936a15 formatter: Make comment formatting consistent and idempotent, part 5 (#32116) (Yuji Sugiura)
- c79ef74 formatter: Make comment formatting consistent and idempotent, part 4 (#32046) (Yuji Sugiura)
- da2f7e6 formatter: Make comment formatting consistent and idempotent, part 2 (#31956) (Yuji Sugiura)
- bacb478 formatter: Make comment formatting consistent and idempotent, part 1 (#31828) (Yuji Sugiura)
- ddbc747 oxfmt: Migrate `lineEnding` in `--migrate biome` (#32236) (Thejesh)
- 3648a70 formatter_htmlish: Keep elements in a block or an Astro expression inline in an SVG `<text>` (#32158) (Yuji Sugiura)
- 127db77 formatter_yaml: Bump oxc-yaml-parser to 0.0.10 (#32156) (Yuji Sugiura)
- db5ecbc oxfmt: Don't let an ignore file ignore its own directory (#31929) (Yunfei He)

### 📚 Documentation

- 0cbac7a oxfmt: State how to skip Svelte and Astro files in the option descriptions (#32481) (Yuji Sugiura)
- 1280a34 formatter: Classify the JS/TS conformance differences (#32121) (Yuji Sugiura)
- 36f13e8 oxfmt: Correct the languages each option affects (#32242) (Yuji Sugiura)
- c47b341 oxfmt: Correct when `htmlWhitespaceSensitivity` applies to Astro (#31882) (Sonsu/이성수)

## [0.84.0] - 2026-12-21

### 💥 BREAKING CHANGES

- d970b18 oxfmt: [**BREAKING**] Format `.svelte` natively (#31593) (Yuji Sugiura)

### 🐛 Bug Fixes

- 910aa93 build: Target baseline x86-64 on Linux by upgrading cc to 1.15.0 (#31845) (Cameron)
- 0d3ba58 formatter_htmlish,oxfmt: Parse embedded JS as an ES module where its reader runs it as one (#31794) (Yuji Sugiura)
- 9d78176 formatter_htmlish,formatter: Lay out markup in an Astro `{}` in parens as JSX's in every `compressHTML` mode (#31787) (Yuji Sugiura)
- adbd1e3 formatter_htmlish,formatter: Follow `jsxSingleQuote` for the attributes htmlish writes in an Astro `jsx` template (#31608) (Yuji Sugiura)
- d0a48f3 formatter_htmlish,formatter: Astro start-tag comments, custom element classes, and whitespace that renders (#31600) (Yuji Sugiura)
- e21033d formatter: Do not indent a binary expression again in a `with` object (#31786) (Yuji Sugiura)
- 5646f1b formatter: Print a comment in right-edge dropped parens after the expression on the first pass (#31603) (Yuji Sugiura)
- 7c6c075 formatter_graphql: Keep escapes in string literals as written (#31596) (Yuji Sugiura)
- e66a51b oxfmt: Keep `.editorconfig` `max_line_length` in `--migrate prettier` (#31537) (Yuji Sugiura)
- ae820fe parser: Reject parameter initializers in TypeScript signatures without bodies (#31494) (Cameron)
- 0893376 parser: Reject trailing commas in TypeScript type argument lists (#31491) (Cameron)
- 3e14cc1 formatter_htmlish,formatter,oxfmt: Resolve the htmlish known issues (#31467) (Yuji Sugiura)
- 11cbda8 formatter_htmlish,oxfmt: Lay out hugged interpolations by one rule across dialects (#31465) (Yuji Sugiura)

### ⚡ Performance

- 62ac508 formatter_core: Propagate group expansion lazily in the printer, and skip flat groups by their summary in fits (#31065) (Yuji Sugiura)

## [0.83.0] - 2026-12-14

### 💥 BREAKING CHANGES

- 753cafc oxfmt: [**BREAKING**] Format `.astro` natively (#31008) (Yuji Sugiura)

### 🚀 Features

- 96e3fd6 oxfmt: Support `--no-ignore=<KIND>` (#25358) (Yuji Sugiura)
- c2d4d16 oxlint: Support `--no-ignore=<KIND>` (#25356) (Yuji Sugiura)
- f24f40a oxfmt: Bump prettier to 3.10.2 and prettier-plugin-svelte to 4.2.0 (#31113) (Yuji Sugiura)
- 2d89f54 formatter/htmlish: Print a part its compiler rejects as written, Astro's too (#31106) (Yuji Sugiura)
- c80ac13 formatter: Write a host's markup in embedded JS, and print what the host masks as it wrote it (#30913) (Yuji Sugiura)
- affb481 formatter: Format Angular 22.3's `++` and `--`, and bump `oxc-htmlish-parser` to 0.0.17 (#31105) (Yuji Sugiura)

### 🐛 Bug Fixes

- 61686aa formatter_htmlish,oxfmt: Fail the format on JS errors in Astro `{}` (#31304) (Yuji Sugiura)
- 19123e2 formatter_core,formatter: Keep the escape of a `${` split across embedded texts (#31296) (Yuji Sugiura)
- e635b3b formatter_markdown: Restart line width after a hard break (#31158) (Yuji Sugiura)
- b5bdd82 formatter_css: Space a comment as an element of the value, and keep the comments before a name's or key's `:` (#31138) (Yuji Sugiura)
- 132e911 formatter: Print a suppressed directive's `;` per `semi`, and put a suppressed node's added `;` before its same-line comment (#31117) (Yuji Sugiura)
- 0f0a272 formatter_htmlish,oxfmt: Keep a `class`'s whitespace under `sortTailwindcss.preserveWhitespace` (#31110) (Yuji Sugiura)
- 5412323 formatter_htmlish: Keep Astro's line break after `<pre>` before a `{}`, and a user element named as the host's children (#31109) (Yuji Sugiura)
- f8d1f86 formatter_htmlish: Keep an element of glued comments on one line where Prettier breaks its items (#31108) (Yuji Sugiura)
- 8fd6fc2 formatter_core,formatter_htmlish,formatter_markdown,oxfmt: Take no indention on an empty line after a literal line, and resume a markdown `<script>` body's text at its column (#30941) (Yuji Sugiura)
- f549b31 formatter_core,formatter: Resolve host IR spliced into an embedded child against the host's roots (#30940) (Yuji Sugiura)

### ⚡ Performance

- 97d18d6 oxlint,oxfmt: Read only the requested Vite+ settings (#30759) (MK (fengmk2))

### 📚 Documentation

- 29ef71b formatter: Put oxc's rules before Prettier and slim down FORMATTER_POLICY (#31313) (Yuji Sugiura)
- 0423d00 formatter: Trim restated code and stale facts from AGENTS.md files (#31161) (Yuji Sugiura)
- cac6bf7 formatter_htmlish,oxfmt: Record two Astro divergences, and name Angular's oracle and its promise across releases (#31111) (Yuji Sugiura)
- a91c919 oxfmt: Clarify steps for modifying Oxfmtrc and testing (#31010) (Yuji Sugiura)

## [0.82.0] - 2026-12-07

### 💥 BREAKING CHANGES

- 03897f7 formatter: [**BREAKING**] `format_with_session` take `Source`, parse JS/TS in place in `oxfmt` (#30467) (overlookmotel)
- 64fc158 formatter: [**BREAKING**] Leave UTF-8 validation to `SourceFormatter::format` (#30465) (overlookmotel)

### 🚀 Features

- 09412d3 formatter_core,formatter,oxfmt: Format a part in the host's own language under `embeddedLanguageFormatting: off`, its syntax error reported (#30800) (Yuji Sugiura)
- 5865752 formatter,formatter_htmlish/angular: Print every pipe expr in `oxc_formatter` (#30712) (Yuji Sugiura)
- 258e01d formatter_htmlish/angular: Format `@defer`'s `when` expressions and `viewport` options (#30618) (Yuji Sugiura)
- b872ffa napi: Expose structured diagnostic codes (#30564) (Boshen)

### 🐛 Bug Fixes

- 191f00c formatter_htmlish: Print a `<script>` / `<style>` body that does not format as written, its lines untouched (#30798) (Yuji Sugiura)
- 286b765 formatter: Print ambient module attributes like import attributes (#30910) (Yuji Sugiura)
- 9234762 oxfmt: Report save and config resolve errors with the relative path (#30903) (Yuji Sugiura)
- ad24f9d formatter_css/less: Print a raw Less variable value verbatim (#30663) (Yuji Sugiura)
- 6856913 oxfmt/lsp: Keep the minimal text edit on char boundaries (#30632) (Divya)
- 3fd7afa formatter_htmlish/angular: Format the tags of an `i18n` element, keeping its content as written (#30603) (Yuji Sugiura)

### ⚡ Performance

- 3a19e81 formatter: Do not copy source text into the arena in non-JS formatters (#30492) (overlookmotel)
- 47cdc94 formatter: `ServerFormatter` bail out before reading file if ignored, unsupported, or config error (#30464) (overlookmotel)
- 6e05af8 oxfmt: Drop the Tokio runtime from the pure Rust CLI (#30665) (Yuji Sugiura)

## [0.81.0] - 2026-11-30

### 💥 BREAKING CHANGES

- 836f56d oxfmt: [**BREAKING**] Format `parser:angular` files by `oxc_formatter_htmlish` (#29885) (Yuji Sugiura)
- c9ff940 formatter_toml: [**BREAKING**] Rework `oxc_formatter_toml` based on `oxc-toml/parser` (#29928) (Yuji Sugiura)
- 783eb98 oxfmt: [**BREAKING**] Stop formatting extension-less `README` file as markdown (#30138) (Yuji Sugiura)

### 🚀 Features

- 0a06514 formatter_htmlish/angular: Format nested pipes (#29921) (Yuji Sugiura)
- c1a8f99 formatter_core: Add `empty_line().without_expand_parent()` (#30144) (Yuji Sugiura)

### 🐛 Bug Fixes

- 9daed1f formatter: Keep a comment after `implements` and an interface's `extends` after the keyword (#30454) (Yuji Sugiura)
- 89a15ba formatter: Keep a comment after `extends` after the keyword (#30453) (Yuji Sugiura)
- b944f13 formatter_css: Keep the content after a block comment ending its line on the next line (#30452) (Yuji Sugiura)
- 1d78c62 oxfmt: Handle directory targets overlapping or mixed with globs (#30548) (Yuji Sugiura)
- 74d6855 oxfmt: Support absolute glob patterns in CLI paths (#30547) (Yuji Sugiura)
- 68fdb4c formatter_css: Bump oxc-css-parser to 0.0.24 and keep SCSS at-rule names and the Less keyword `-` as written (#30395) (Yuji Sugiura)
- 6995724 formatter_css: Make `/` spacing symmetric and space math-function operators (#30392) (Yuji Sugiura)
- d5e8529 formatter: Hug negated logical conditions in statement heads (#30391) (Yuji Sugiura)
- a6dbdae formatter_css: Space block comments around a declaration's `:` as in a media feature (#30312) (Yuji Sugiura)
- 5d44160 formatter_css: Print a commented `@import` prelude as an uncommented one (#30309) (Yuji Sugiura)
- 570f5bc formatter_css: Print a commented `@media` query as an uncommented one (#30308) (Yuji Sugiura)
- f7d158d formatter_css: Print a commented `@supports` declaration as in a rule (#30307) (Yuji Sugiura)
- 328b70a formatter_css: Keep a comment before an at-rule prelude in front of it (#30245) (Yuji Sugiura)
- 0520d5d formatter,formatter_css: Keep strings as written in a css-in-js selector holding `${}` (#30227) (Yuji Sugiura)
- 48d0f88 formatter_core: Keep `without_expand_parent()` on texts `map_text_in_ir` rewrites (#30226) (Yuji Sugiura)
- 58b07b7 formatter_htmlish/angular: Keep a block's markers glued when its body's edge is whitespace-only text (#30252) (oxc-captain[bot])
- 0397e63 oxfmt: Match `.editorconfig` sections as the spec says (#30225) (Yuji Sugiura)
- c02cbe4 formatter_yaml: Count a keep-chomped scalar's lone space-only EOF line as yaml@2 does (#30222) (Yuji Sugiura)
- 79ab8e9 formatter_yaml: Re-indent block scalar content with an explicit indentation indicator (#30217) (Yuji Sugiura)
- b54b83c formatter_htmlish: Keep a `{{ }}` holding a reference to a quote as written (#30211) (Yuji Sugiura)
- 0ec0e12 formatter,formatter_htmlish/angular: Break a conditional before a pipe with its closing paren (#30206) (Yuji Sugiura)
- 16c3d72 formatter_htmlish/angular: Lay out a nested pipe's parens as JS does a binary's (#30201) (Yuji Sugiura)
- 9343247 formatter_htmlish: Break `{{ }}` only when it does not fit on its own (#30157) (Yuji Sugiura)
- b172afc formatter_htmlish/angular: Keep a block glued when only whitespace-only text is outside it (#30154) (Yuji Sugiura)
- e7ed925 formatter_htmlish: Respect html-in-js placeholders in `<script type="text/html">` (#29936) (Yuji Sugiura)
- f35d090 formatter_htmlish/angular: Hug lone expression with alias in directive (#29924) (Yuji Sugiura)
- 60ccf19 formatter_htmlish/angular: Indent the pipes of a binding whose code is a pipe in parens (#29923) (Yuji Sugiura)
- 558c03c formatter_htmlish/angular: Format `@let` name even with `embeddedLanguageFormatting: off` (#29887) (Yuji Sugiura)
- c935a1c formatter: Resume newlines in md-in-js (#30146) (Yuji Sugiura)
- c7f6275 formatter_yaml,formatter_toml: Keep a blank line in a broken group without expanding it (#30145) (Yuji Sugiura)
- 105c2da formatter_toml: Expand an array holding a multi-line string, as in JS and YAML (#29940) (Yuji Sugiura)
- 04c1fcc formatter_core: Keep non-expanding multi-line text flat in embedded code blocks (#29939) (Yuji Sugiura)

### ⚡ Performance

- 11baabc formatter_htmlish: Print tags as written as source slices (#30317) (Yuji Sugiura)
- 4dc97cc oxlint,oxfmt: Stat config candidates before reading a directory (#30324) (Yuji Sugiura)

### 📚 Documentation

- 29f6ea9 formatter: Reclassify comment divergences under the revised placement policy (#30450) (Yuji Sugiura)
- c925a91 formatter_css: Merge the divergences sharing a rule (#30313) (Yuji Sugiura)
- 653c7a2 oxfmt: Name interpolation-in-broken-parent for Vue and Angular alike (#30207) (Yuji Sugiura)
- 2fb0104 formatter_htmlish,oxfmt: Sync comments with the native Angular route (#29888) (Yuji Sugiura)
- af67db1 oxfmt: Note current limitation multiline content in xxx-in-markdown (#29929) (Yuji Sugiura)

## [0.80.0] - 2026-11-23

### 🚀 Features

- 42f62d6 formatter/sort_imports: Break ties for the same source by subgroup (#29817) (leaysgur)
- d3af78a formatter_htmlish/angular: Support Tailwind class sorting (#29737) (leaysgur)
- 0fe3d0c formatter_htmlish/angular: Format template JS expressions (#29726) (leaysgur)

### 🐛 Bug Fixes

- f1816d8 formatter_htmlish: Count a blank line after unclosed element (#29881) (leaysgur)
- 488a9fa formatter: Break an assigned class's heritage as a class anywhere else (#29869) (leaysgur)
- 7caf3be oxfmt: Run `WalkRunner` in `block_in_place()` to avoid hang with 1 Tokio worker (#29728) (Yuji Sugiura)

## [0.79.0] - 2026-11-16

### 🚀 Features

- 21e1fc1 formatter_graphql: Support empty selection sets and braced unicode escapes (#29345) (leaysgur)
- 292f216 oxfmt: Bump prettier to 3.10.1 (#29333) (leaysgur)

### 🐛 Bug Fixes

- 552732b formatter: Fix parenthesized `TSInstantiationExpression` issue (#29389) (leaysgur)
- 7e41638 parser: Keep whole parenthesized `TSInstantiationExpression` with `preserve_parens: false` (#29359) (leaysgur)
- d41ed14 formatter: Keep the `;` of a lone statement in a Vue event handler (#29354) (leaysgur)
- 58d7356 formatter: Break a conditional type alias with a generic constructor type after `=` (#29411) (leaysgur)
- 59b8eaa formatter: Print binaryish or `yield` args like `return` (#29407) (leaysgur)
- d6632f3 formatter: Keep a comment after `TSPropertySignature`'s `:` (#29393) (leaysgur)
- cf50f9b formatter: Keep a blank line between dangling comments (#29392) (leaysgur)
- e648de6 formatter: Print sequence in `yield` and unary like in `return` (#29353) (leaysgur)
- 547684d formatter: Keep parens around `<` on the left of `>` (#29351) (leaysgur)
- 16b84d3 formatter/htmlish: Print CDATA sections as nodes of their own (#29348) (leaysgur)
- f9f2385 formatter_css: Print `@supports selector()` like rule selector (#29343) (leaysgur)
- f31a8d1 formatter: Align union hug and conditional branch (#29261) (leaysgur)
- 4d50307 formatter_htmlish: Keep attrs holding character reference (#29257) (leaysgur)
- 1905d2b formatter_markdown: Keep whitespace as written only between two CJ characters (#29170) (leaysgur)
- 49b832a formatter_htmlish/vue: Preserve `v-for` alias holding `in|of` (#29156) (leaysgur)

### 📚 Documentation

- 0467739 formatter: Classify js/ts conformance failures for prettier 3.10 (#29336) (leaysgur)
- 9660ce4 oxfmt: Update htmlish and oxfmt divergences (#29334) (leaysgur)

## [0.78.0] - 2026-11-09

### 🐛 Bug Fixes

- 449e91f oxfmt: Format ts-in-astro as TSX (#29080) (leaysgur)
- fd51bff jsdoc: Handle every line terminators as newline (#28902) (leaysgur)
- 2f80765 formatter_toml: Format whitespace-only document to empty (#28899) (leaysgur)
- 5e1e02c formatter_graphql: Allow empty document (#28898) (leaysgur)
- 06e72c0 formatter/tailwind: Normalize CR in Tailwind template with `preserveWhitespace` (#28896) (leaysgur)

### ⚡ Performance

- 934ca98 formatter: Use `Arc` for tailwind options across embedding (#29079) (leaysgur)
- dde9c5c formatter_htmlish: Skip `</script` escape if possible (#29078) (leaysgur)
- dc4d918 formatter: Format embedded expr of one name without parsing (#29077) (leaysgur)

## [0.77.0] - 2026-11-06

### 💥 BREAKING CHANGES

- 00d1a67 oxfmt: [**BREAKING**] Format `parser:vue` files by `oxc_formatter_htmlish` (#28848) (leaysgur)

### 🚀 Features

- 119d82f formatter: Format a template's expressions and handlers as `JsRoot` (#28846) (leaysgur)

### 🐛 Bug Fixes

- fa66fde oxlint,oxfmt: Resolve Vite+ config root from the config file directory (#28801) (MK (fengmk2))
- 4d4104d formatter_htmlish: Preserve `doctype` case in embedded (#28797) (leaysgur)
- ebfd40a formatter: Sort Tailwind calls printed as member chains (#28800) (Yuji Sugiura)
- e62e5cb formatter: Decide quotes of a Tailwind key printed as one class (#28798) (Yuji Sugiura)
- 959edc1 formatter: Don't sort templates in nested non-Tailwind calls (#28794) (Yuji Sugiura)
- 94fbef5 formatter_css: Treat comments in `style` attr as fill items (#28832) (leaysgur)
- 255c5cc formatter: Measure Tailwind class argument after collapsing whitespace (#28745) (Lee Jaeha / Adam)
- e6c4fef formatter: Decide template and object key layouts from collapsed Tailwind classes (#28791) (Yuji Sugiura)
- 0b44164 formatter: Decide JSX opening element layout from collapsed Tailwind class string (#28744) (Lee Jaeha / Adam)

### ⚡ Performance

- 2766d07 oxfmt: Spawn Prettier workers on demand (#28789) (YT)
- 07627f7 oxfmt: Use worker_threads for tinypool again (#28787) (Yuji Sugiura)

## [0.76.0] - 2026-11-02

### 💥 BREAKING CHANGES

- 296623d oxfmt: [**BREAKING**] Format `parser:html` files by `oxc_formatter_htmlish` (#28273) (Yuji Sugiura)

### 🚀 Features

- 336b2c1 oxfmt: Support html-in-js templates closing a dynamic tag name (#28389) (Yuji Sugiura)
- 36e5ddb oxfmt: Add debug span for reading files (#28204) (leaysgur)

### 🐛 Bug Fixes

- fef809a formatter_htmlish: Handle XHTML (#28703) (leaysgur)
- fb3aefa formatter: Keep source parens around html-in-js placeholders past comments (#28381) (Yuji Sugiura)
- e738dae formatter: Quote keys added in an HTML event handler with single quotes (#28380) (Yuji Sugiura)
- 2e7a629 oxfmt: Format HTML in a `<script>` body as an embedded part (#28379) (Yuji Sugiura)

### 📚 Documentation

- a82ce83 oxfmt: Update unclassified divergence (#28685) (Yuji Sugiura)
- 01ed68a oxfmt,formatter_htmlish,formatter: Clean up behavior comments (#28384) (Yuji Sugiura)

## [0.75.0] - 2026-10-27

### ⚡ Performance

- 7948f0b formatter_core: Shrink `FormatElement` to 16B (#28012) (leaysgur)

## [0.74.0] - 2026-10-19

### 🐛 Bug Fixes

- 529b057 formatter_core: Keep front matter verbatim when body starts with indented delimiter (#27946) (leaysgur)
- a64677e formatter: Print JSDoc embedded snippets with LF (#27821) (leaysgur)
- 2c1cc20 formatter: Keep comment only Vue bindings as-is (#27820) (leaysgur)
- 5605362 oxfmt: Validate editorconfig as like oxfmtrc (#27778) (leaysgur)
- 5b2acb0 formatter_core: Report error position releative to CRLF source (#27777) (leaysgur)
- c78e80e formatter_core: Report parse error positions relative to the BOM-headed source (#27776) (leaysgur)
- 3a980c9 formatter_toml: Handle BOM like other languages (#27775) (leaysgur)
- 97c9fc4 oxfmt: Handle BOM in config JSON (#27774) (leaysgur)
- 28eb4a7 oxfmt: Print trailing newline for `--list-different` (#27773) (leaysgur)

### 📚 Documentation

- 1325225 oxfmt: Update useless comment prefix (#27956) (leaysgur)
- 8a3a6c8 oxfmt: Update stale notes on the JSDoc string-out channel and fixture origins (#27824) (leaysgur)

## [0.73.0] - 2026-10-13

### 💥 BREAKING CHANGES

- 1ef2888 oxfmt: [**BREAKING**] Improve `--migrate prettier` (#27444) (leaysgur)
- c2e6d5f formatter_toml: [**BREAKING**] Add `oxc_formatter_toml` crate wrapping `oxc-toml` (#27365) (leaysgur)

### 🚀 Features

- ce4e8dc oxfmt: Support `overrides[].parser` -> `associations[].language` migration (#27475) (leaysgur)
- a495e82 oxfmt: Support `associations` config to specify language over filepath (#27437) (leaysgur)
- 77f8156 oxfmt/lsp: Show root config errors to LSP client (#26014) (Sysix)
- c1adce3 oxfmt/lsp: Support astro language (#27388) (leaysgur)
- 4f024a1 oxfmt: Support astro plugin in `--migrate prettier` (#27387) (leaysgur)
- 5db28fa oxfmt: Support Astro via `prettier-plugin-astro@1.x` (#27386) (leaysgur)

### 🐛 Bug Fixes

- 76ec31b formatter_css: Support css-in-js placeholders in property names and conditions (#27640) (leaysgur)
- 99bb268 formatter_css: Keep css-in-js placeholder as media type (#27639) (leaysgur)
- 372849e formatter: Fix crash on css-in-js comment containing interpolation (#27638) (leaysgur)
- b6eb914 oxfmt: Normalize symlink targets in CLI snapshots (#27498) (camc314)
- 5dae56f oxfmt/lsp: Return error on config resolving error (#26003) (Sysix)
- 2349a31 oxfmt: Follow symlinked configs in discovery (#27389) (leaysgur)
- db360de oxfmt: Load svelte plugin for svelte-in-mdx-in-md (#27369) (leaysgur)
- 6e573f9 oxlint,oxfmt: Set stderr blocking (#27363) (leaysgur)
- d730fdd formatter_core: Leave blank frontmatter without dispatcher (#27359) (leaysgur)

### 📚 Documentation

- 408d87f oxfmt: Simplify oxfmtrc docs (#27432) (leaysgur)
- 902e188 oxfmt: Update how `embeddedLanguageFormatting` option works (#27362) (leaysgur)

## [0.72.0] - 2026-10-05

### 💥 BREAKING CHANGES

- e2c68b1 oxfmt: [**BREAKING**] Format `parser:markdown` files by `oxc_formatter_markdown` (#27256) (leaysgur)

### 🐛 Bug Fixes

- 7d0e54d formatter_markdown: Preserve line breaks around Chinese/Japanese characters in all `proseWrap` (#27331) (leaysgur)
- e9ae2d8 formatter_css: Fix layouts found in mdn-content repo (css-in-md) (#27326) (leaysgur)
- df85b4c oxfmt: Keep blank lines after a line break in Prettier Doc to IR (#27325) (leaysgur)
- dd72fbf formatter_markdown: Keep container columns as spaces under `useTabs` (#27277) (leaysgur)
- 1686018 oxfmt: Make one state `conditionalGroup` fit up to first `hardline` (#27275) (leaysgur)
- 267557c formatter,oxfmt: Embed only original JSDoc plugin supported languages (#27241) (leaysgur)
- 2606c60 oxfmt: Do not re-include a file below an excluded directory with a negated pattern (#27237) (Nicolas Le Cam)
- c2de02b formatter: Decide embedded template layout from AST, not source shape (#27218) (leaysgur)
- 6da7657 oxfmt: Render diagnostics with source in Stdin mode (#27130) (leaysgur)
- e9b2ec5 oxfmt/lsp: Reload `.prettierignore` on watched file change (#27129) (leaysgur)
- 30eb463 oxfmt: Check global ignores before resolving nested config in Stdin mode (#27128) (leaysgur)

### ⚡ Performance

- 0aba566 oxfmt: Do not resolve root js config from nested context (#27147) (leaysgur)

### 📚 Documentation

- af4b269 oxfmt: Document why `format()` API does not take cwd (#27131) (leaysgur)

## [0.71.0] - 2026-09-28

### 🚀 Features

- e0b1f9f oxfmt: Bump bundled Prettier version to 3.9.9 (#27002) (leaysgur)
- 342527d oxfmt: Bump bundled Prettier version to 3.9.8 (#26999) (leaysgur)

### 🐛 Bug Fixes

- 1f7b8ad oxfmt: Allow repeated CLI calls in the same process (#27051) (Liang)

## [0.70.0] - 2026-09-21

### 🚀 Features

- 415b742 oxlint,oxfmt: Do not discover nested config in Vite+ mode (#26763) (leaysgur)

## [0.69.0] - 2026-09-21

### 🚀 Features

- 809090c oxlint,oxfmt: Find all `vite.config.*` variants (#26755) (leaysgur)

### 📚 Documentation

- 8fa3617 oxfmt: Unify DIVERGENCES reference and drop notes (#26750) (leaysgur)

## [0.68.0] - 2026-09-14

### 🚀 Features

- 586f27a formatter_core: Add `prefix_align` builder and `Tag::(Start|End)Prefix` (#26520) (leaysgur)

### 🐛 Bug Fixes

- d35d89f oxfmt: Skip shutdown delay on fixed Node 24 releases (#26518) (Pablo García)
- aef8b4a formatter_css: Handle less-test-suites failures (#26513) (leaysgur)
- 876fbe3 oxfmt: Expand `Fill` parts in tsx-in-vue (#26427) (leaysgur)

## [0.67.0] - 2026-09-07

### 🐛 Bug Fixes

- f7acdc0 formatter: Treat a JSDoc cast target as opaque in chain layouts (#26375) (leaysgur)
- 3b054de formatter_graphql: Align comment printing after open `{` (#26271) (leaysgur)
- 5f9580d oxfmt: Bump prettier-plugin-tailwindcss (#26273) (leaysgur)

### ⚡ Performance

- 1cad286 oxfmt: Match editorconfig once per file (#26239) (Yuji Sugiura)
- 260c5eb oxfmt: Match `overrides` once per file (#26238) (leaysgur)
- 61565bc oxfmt: Share resolved `FormatConfig` via `Arc` instead of cloning per file (#26237) (leaysgur)

### 📚 Documentation

- 4fabdcc formatter,formatter_css,formatter_graphql,formatter_yaml: Update DIVERGENCES.md (#26267) (leaysgur)

## [0.66.0] - 2026-08-31

### 🐛 Bug Fixes

- faf11d9 formatter_yaml: Keep trailing whitespace in block scalars (#26072) (leaysgur)

### ⚡ Performance

- ac4785a diagnostics: Use fixed ANSI styles (#26130) (Boshen)

### 📚 Documentation

- 181953b oxfmt,formatter_core,formatter,formatter_yaml,formatter_css,formatter_graphql: Extract `DIVERGENCES.md` out from `AGENTS.md` (#26121) (leaysgur)

## [0.64.0] - 2026-08-18

### 🚀 Features

- c07fe7c oxfmt: Support `experimentalOperatorPosition` (#25643) (leaysgur)

### 🐛 Bug Fixes

- a38f7b3 oxlint,oxfmt: Apply .gitignore only to walk targets, not explicitly named files (#25531) (leaysgur)
- 1a83a8d oxfmt: Mirror printer line suppression and restore dedent-to-root (#25573) (leaysgur)

### 📚 Documentation

- 223e785 oxfmt/conformance: Update notes on conformance (#25757) (Yuji Sugiura)
- 673dc6d oxfmt: Move some docs from AGENTS.md to code comment (#25649) (leaysgur)
- fed6681 oxfmt: Skip expanding overrides options (#25572) (leaysgur)

## [0.63.0] - 2026-08-10

### 🚀 Features

- fd02a89 oxfmt: Dispatch yaml-in-css(frontmatter) to `oxc_formatter_yaml` (#25336) (leaysgur)
- ab12665 formatter_core: Add `hardlineWithoutBreakParent` equivalent IR (#25273) (leaysgur)

### 🐛 Bug Fixes

- 95dc917 oxfmt: Drop IR Space at line start for js-in-xxx (#25460) (leaysgur)
- ab52a59 formatter: Format xxx-in-js inside JSDoc js fence (#25414) (leaysgur)
- 1a2c64a formatter,oxfmt: Apply effective print width for JSDoc fence (#25413) (leaysgur)
- 2eaede9 formatter_core: Unify leading-BOM handlings (#25340) (leaysgur)

### ⚡ Performance

- c9d1a5b oxfmt: Spawn tinypool lazily (#25298) (leaysgur)

### 📚 Documentation

- 6eae5c9 formatter,oxfmt: Record embed-layer decisions in place (#25422) (leaysgur)

## [0.62.0] - 2026-08-03

### 💥 BREAKING CHANGES

- 0c16cb5 oxfmt: [**BREAKING**] Format parser:yaml files by oxc_formatter_yaml (#24890) (leaysgur)

### 🚀 Features

- 1b57f78 oxfmt: Support tsx-in-vue (#25063) (leaysgur)
- be7f6da oxfmt: Colorize diff file list in check mode (#25061) (leaysgur)

### 🐛 Bug Fixes

- 20f68e7 oxlint,oxfmt: Respect `.gitignore` for walk targets and explicit paths (#25133) (leaysgur)
- a9e76e9 oxfmt: Rework tsx-in-vue support (#25106) (leaysgur)
- f56009a oxfmt: Correct prose about comment width in fits measurement (#25054) (leaysgur)
- 22fdda4 oxfmt/conformance: Fix typo (#25053) (leaysgur)
- e6e584b oxfmt: Type jsdoc. enum options (#25008) (leaysgur)

### 📚 Documentation

- eaa7c69 formatter_core: Extract FORMATTER_POLICY (#25233) (leaysgur)

## [0.61.0] - 2026-07-27

### 🚀 Features

- eabfe01 oxfmt/lsp: Support `oxc.fmt.disableNestedConfig` (#24965) (leaysgur)

### 🐛 Bug Fixes

- e037709 formatter: Stop preserving indent for embedded template exprs (#24972) (leaysgur)
- ae1a39b formatter_css: Align wrapped selector-arg indent (#24971) (leaysgur)
- 9213560 config: Preserve defineConfig field JSDoc (#24326) (周星星同学)

## [0.60.0] - 2026-07-20

### 🐛 Bug Fixes

- 6fe866a oxfmt: Keep tailwind classes glued to template expr with `preserveWhitespace` (#24609) (leaysgur)
- 33e32d8 formatter_css: Use `line_suffix` for EOL line comment (#24580) (leaysgur)

## [0.59.0] - 2026-07-13

### 🚀 Features

- 92f154a oxlint,oxfmt: Auto-discover `.mts` config files (#24357) (camc314)

### 🐛 Bug Fixes

- 8337835 linter: Error on `ignorePatterns` that cannot match files aoutside the config directory (#24341) (leaysgur)
- 415fe1e oxfmt: Error on ignorePatterns that cannot match files outside the config directory (#24286) (leaysgur)
- eeabc4a formatter_css: Bail on EOF-recovered parse errors (#24282) (leaysgur)

## [0.58.0] - 2026-07-06

### 🚀 Features

- 4f4313e formatter_css: Update oxc-css-parser 0.0.5 (#24120) (leaysgur)
- 0ccd8a1 formatter_graphql: Update oxc-graphql-parser 0.0.5 (#24106) (leaysgur)
- 89ec3d9 formatter_core: Add literal line and root indention primitives (#24051) (leaysgur)

### 🐛 Bug Fixes

- 2121a55 oxfmt: Reuse tinypool process during the same LSP process (#24197) (leaysgur)
- cd2452e formatter_css: Align SCSS output to Prettier 3.9.1 (#24097) (leaysgur)
- ea5d095 oxfmt: Update `--migrate prettier` (#23963) (leaysgur)

## [0.57.0] - 2026-06-29

### 💥 BREAKING CHANGES

- 259e0cd oxfmt,formatter_graphql: [**BREAKING**] Support draft syntax with removing prettier fallback (#23326) (leaysgur)
- accbc49 oxfmt: [**BREAKING**] Format `parser:css,less,scss` files + css-in-js by `oxc_formatter_css` (#23321) (leaysgur)

### 🚀 Features

- 01de9ec oxfmt: Format `parser:graphql` files by `oxc_formatter_graphql` (#23318) (leaysgur)

### 🐛 Bug Fixes

- 48e2d78 formatter_css: Improve major prettier diffs (#23327) (leaysgur)
- f7d1f50 oxlint, oxfmt: Enable `disable_old_builder` Cargo feature for `oxc_ast` crate (#23886) (overlookmotel)
- d86f60b lsp: Normalize user config path to watch pattern (#23723) (Sysix)

### 📚 Documentation

- b4d0dc9 oxfmt,formatter,formatter_css,formatter_core: Update AGENTS.md (#23814) (leaysgur)

## [0.56.0] - 2026-06-22

### 🐛 Bug Fixes

- 37a34a1 oxfmt/lsp: Avoid newlines line ending changes (#23463) (Sysix)

## [0.55.0] - 2026-06-15

### 🚀 Features

- 0c6fb23 oxfmt: Format `parser:json-stringify` files by `oxc_formatter_json` (#23194) (leaysgur)

### 🐛 Bug Fixes

- 956309a lsp: Use protocol line breaks for positions (#23329) (konh)
- 769de65 oxfmt: Handle compound json extensions (#23198) (leaysgur)

## [0.54.0] - 2026-06-08

### 🚀 Features

- 3da77e0 oxfmt: Format `parser:json5` files by `oxc_formatter_json` (#22990) (leaysgur)
- c786f0d oxfmt: Format `parser:jsonc` files by `oxc_formatter_json` (#22913) (leaysgur)

### 🐛 Bug Fixes

- 2aedd52 oxfmt: Avoid JS promise rejects for all TSFN call sites (#23107) (leaysgur)

### 📚 Documentation

- f88961a oxfmt: Annotate each config option with supported languages (#22953) (leaysgur)

## [0.53.0] - 2026-06-01

### 🚀 Features

- d75cbbf oxfmt: Format `parser:json` files by `oxc_formatter_json` (#22709) (leaysgur)

### 🐛 Bug Fixes

- d3cdd62 oxfmt: Skip formatting for whitespace-only file (#22780) (leaysgur)

### 📚 Documentation

- 845f393 oxfmt,formatter,formatter_json,formatter_core: Add/update AGENTS.md (#22873) (leaysgur)

## [0.52.0] - 2026-05-26

### 🚀 Features

- 16b8058 oxfmt: Support `vite-plus/resolveConfig` for vite.config.ts (#22454) (leaysgur)

## [0.51.0] - 2026-05-19

### 🐛 Bug Fixes

- 8ee946f formatter/sort_imports: Use label to classify lines (#22512) (leaysgur)
- 8c1da44 formatter: Normalize destructuring keys in DCR (#22478) (camc314)

## [0.50.0] - 2026-05-15

### 💥 BREAKING CHANGES

- 21bb5d1 oxfmt: [**BREAKING**] Avoid config pre-scan (#22258) (leaysgur)

### 🐛 Bug Fixes

- 441d724 oxfmt: Fix "race probe" logic with unit tests (#22378) (leaysgur)
- 43b9978 formatter/sort_imports: Treat subpath imports as internal (#22440) (leaysgur)
- 4dd83dd oxfmt: Send expandedStates variants as shared refs (#22366) (leaysgur)

### ⚡ Performance

- 123c493 oxfmt: Reduce more syscalls (#22380) (leaysgur)

## [0.49.0] - 2026-05-11

### 💥 BREAKING CHANGES

- 5c6c390 oxfmt: [**BREAKING**] Respect more git ignore options, align with Oxlint (#22210) (leaysgur)

### 🚀 Features

- 6e8e818 oxfmt: Experimental .svelte support (#21700) (leaysgur)

### ⚡ Performance

- b756682 oxfmt: Optimize nested config prescan (#22232) (Jovi De Croock)

## [0.48.0] - 2026-05-05

### 🛡️ Security

- 82dbbec deps: Update npm packages (major) (#21558) (renovate[bot])

## [0.47.0] - 2026-04-27

### 🚀 Features

- 3bc54a9 oxfmt: Respect nested config for `--stdin-filepath` (#21627) (leaysgur)
- 144f27a oxfmt: Respect ignore settings for `--stdin-filepath` (#21625) (leaysgur)
- 81c7ae4 oxfmt/lsp: Add vite plus version to server info (#21586) (Sysix)

### 🐛 Bug Fixes

- 38d1e82 oxfmt/lsp: Format non `file://` URIs without a authority (#21647) (Sysix)
- 0dce3c6 oxfmt: Handle invalid `overrides` config without panic (#21661) (Yuji Sugiura)

### ⚡ Performance

- db6c603 oxfmt/lsp: Avoid clones on lsp options deserializion (#21749) (Sysix)

## [0.46.0] - 2026-04-20

### 🚀 Features

- 5aa7fe1 oxfmt: Add `--disable-nested-config` CLI flag (#21514) (leaysgur)
- b5cb8d1 oxfmt: Update prettier to 3.8.3 (#21451) (leaysgur)
- 16713d5 oxfmt/cli: Support per-directory config (#21103) (leaysgur)
- 952de06 oxfmt/lsp: Support per-directory config (#21081) (leaysgur)

### 🐛 Bug Fixes

- 6f49fad oxfmt: Respect nested config.`ignorePatterns` (#21489) (leaysgur)
- 7c98d52 oxfmt: Do not panic on finding invalid nested config (#21461) (leaysgur)

### ⚡ Performance

- df27b48 oxfmt: Skip ancestors check when no nested config found (#21517) (leaysgur)
- 5e1522a oxfmt: Do not occupy the rayon thread solely for handover (#21408) (leaysgur)

## [0.45.0] - 2026-04-13

### 🚀 Features

- e3081e1 oxfmt: Gate `vite.config.ts` recognition behind `VP_VERSION` env var (#21295) (leaysgur)
- 5b0b573 oxfmt: Update prettier to 3.8.2 (#21294) (leaysgur)
- 0d67834 oxfmt: Show hint for all files are ignored case (#21154) (leaysgur)

### 🐛 Bug Fixes

- ec7f6ed oxlint, oxfmt: Apply `check_for_writer_error` to `.flush()` (#21343) (Craig Morrison)
- 22babde oxfmt: Fix unicode char escaping (#21162) (leaysgur)
- 94fe774 oxfmt: Handle paths with consecutive leading slashes (#21155) (leaysgur)
- 50c389b oxfmt: Support `.editorconfig` `quote_type` (#20989) (leaysgur)

## [0.44.0] - 2026-04-06

### 🚀 Features

- 35cf6e8 oxfmt: Add node version hint for ts config import failures (#21046) (camc314)

### 🐛 Bug Fixes

- 9d45511 oxfmt: Propagate file write errors instead of panicking (#20997) (leaysgur)
- 4216380 oxfmt: Support `.editorconfig` `tab_width` fallback (#20988) (leaysgur)
- d10df39 formatter: Resolve pending space in fits measurer before expanded-mode early exit (#20954) (Dunqing)

## [0.43.0] - 2026-03-30

### 🚀 Features

- 6ef440a oxfmt: Support bool for object style options (#20853) (leaysgur)
- 23050fa oxfmt: Support markdown-in-js substitution (#20683) (leaysgur)
- 4087295 oxfmt: Support angular-in-js substitution (#20676) (leaysgur)

## [0.42.0] - 2026-03-24

### 🚀 Features

- 416865a formatter,oxfmt: Add doc comments for `JsdocConfig` (#20644) (leaysgur)
- 4fec907 formatter: Add JSDoc comment formatting support (#19828) (Dunqing)
- c21c5a7 oxfmt: Support html-in-js substitution (#20193) (leaysgur)
- c5aeae4 formatter,oxfmt: Support `/* LANG */` comment for gql|html-in-js (#20224) (leaysgur)

### 🐛 Bug Fixes

- 828b56a oxfmt: Re-export all nested types (#20636) (leaysgur)
- c1b461b oxfmt/lsp: Revert #19977, prefer file extension over languageId for format strategy (#20623) (Sysix)
- d35b25f formatter,oxfmt: Remove redundant space after soft_line_break_or_space (#20562) (leaysgur)
- f8c452a formatter,oxfmt: Handle css-in-js comment inside template (#20452) (leaysgur)
- 7c233f4 formatter,oxfmt: Handle nested `BinaryExpression` for tailwind trailing spaces (#20450) (leaysgur)
- 71628e6 formatter,oxfmt: Sort imports should not flush Empty line (#20443) (leaysgur)

## [0.41.0] - 2026-03-16

### 🚀 Features

- d22c443 oxfmt: Export `OxfmtConfig` type (#20275) (leaysgur)
- a11ecff oxfmt/lsp: Respect `angular` language id as `.component.html` file (#20242) (Sysix)

### 🐛 Bug Fixes

- f908742 oxfmt: Revert #20326 partially (#20413) (leaysgur)
- 68fb0d0 oxfmt: Skip vite.config.ts which fails to import (#20326) (leaysgur)
- 88ee826 oxfmt: Handle literalline for script-in-vue (#20130) (leaysgur)
- 1c07b3b diagnostics: Handle `WouldBlock` in stdout writes to prevent panic (#20295) (Boshen)

## [0.40.0] - 2026-03-12

### 🐛 Bug Fixes

- 96f761f oxfmt: Ensure stdin blocking mode is set for non-TTY environments (#20289) (camc314)
- bc20217 oxlint,oxfmt: Omit useless `| null` for `Option<T>` field from schema (#20273) (leaysgur)

## [0.39.0] - 2026-03-12

### 🐛 Bug Fixes

- 4ea67de oxlint,oxfmt: Skip `vite.config.ts` exports `defineConfig(fn)` (#20260) (leaysgur)
- 11a2b45 oxfmt: Skip `vite.config.ts` w/o `.fmt` field in auto-discovery (#20254) (leaysgur)

## [0.38.0] - 2026-03-11

### 🚀 Features

- 95943aa oxfmt: Support `vite.config.*` `.fmt` field (#20197) (leaysgur)
- 172fc07 oxfmt: .js/.ts config file support (#20135) (leaysgur)

### 🐛 Bug Fixes

- e483569 oxfmt: Avoid double-escaping in css-in-js (#20211) (leaysgur)

## [0.37.0] - 2026-03-09

### 🚀 Features

- ee26215 oxfmt: Support css-in-js substitution (#20019) (leaysgur)
- 0f0ff51 oxfmt: Display default settings was used message in cli stats (#19939) (leaysgur)
- 88815b8 oxfmt: Reintroduce stats line for write mode (#19938) (leaysgur)

### 🐛 Bug Fixes

- ee0491e apps,napi: Explicitly specify libs in tsconfigs (#20071) (camc314)
- 92f4490 oxfmt: Apply `is_ignored_dir` for glob paths too (#20056) (leaysgur)
- 114f974 oxfmt/lsp: Prefer language_id over file extension when formatting (#19977) (copilot-swe-agent)

### ⚡ Performance

- 2baa5fb napi: Unify build-test profile to coverage for cache sharing (#20090) (Boshen)

## [0.36.0] - 2026-03-02

### 🚀 Features

- 4888a99 oxfmt/lsp: Support other schemes beside `file://` and `untitled://` (#19872) (Sysix)
- 14a0181 oxfmt: Support `graphql()` variant for gql-in-js (#19703) (leaysgur)
- ca68ea6 oxfmt: Support gql-in-js substitution (#19670) (leaysgur)
- 035933c formatter,oxfmt: Support js-in-vue (partially) (#19514) (leaysgur)

### 🐛 Bug Fixes

- 8e3842d oxfmt: Avoid embedded TSFN crash by returning errors as data (take2) (#19806) (Yuji Sugiura)
- e540585 oxfmt: Support tailwind sort for CSS/LESS/SCSS (#19803) (leaysgur)
- 93bb861 formatter: Trim trailing whitespace before breaking line (#19740) (leaysgur)

## [0.35.0] - 2026-02-23

### 🚀 Features

- 984dc07 oxfmt: Strip `"experimental"SortXxx` prefix (#19567) (leaysgur)

### 🐛 Bug Fixes

- d7b63a4 oxfmt: Update API types for `sortPackageJsonOptions` (#19569) (leaysgur)

## [0.34.0] - 2026-02-19

### 🚀 Features

- 652c346 oxfmt/lsp: Support `untitled://` schema (#19287) (Sysix)

### 🐛 Bug Fixes

- 6c61b70 oxfmt: Fix outdated `sortImports.groups` doc comments (#19513) (leaysgur)

## [0.33.0] - 2026-02-16

### 💥 BREAKING CHANGES

- 9c34f72 formatter/sort_imports: [**BREAKING**] Report invalid group name with renaming `side-effect` > `side_effect` (#19416) (leaysgur)

### 🚀 Features

- 4baebef formatter/sort_imports: Support `{ newlinesBetween: bool }` inside `groups` (#19358) (leaysgur)
- d1c2fb6 formatter/sort_imports: Support `customGroups` attributes(`selector` and `modifiers`) (#19356) (leaysgur)

### 🐛 Bug Fixes

- f084ea6 oxfmt: Explicitly pass `process.env` for the forked process (#19380) (Long Ho)
- 90ec3d2 oxfmt: Update tailwind plugin which fixes crash on non-js file (#19353) (leaysgur)

## [0.29.0] - 2026-02-10

### 💥 BREAKING CHANGES

- 856a01f formatter/sort_imports: [**BREAKING**] Replace prefix match with glob pattern in `customGroups.elementNamePattern` (#19066) (leaysgur)

### 🚀 Features

- 91e67f3 oxfmt/lsp: Do not refer `.gitignore` (#19206) (leaysgur)
- 23c0753 oxfmt: Better Tailwind CSS intergration (#19000) (Dunqing)
- 87a920d ci: Add riscv64 and s390x napi targets for oxlint and oxfmt (#19039) (Boshen)
- 8536dce oxfmt: Support glob for CLI paths (#18976) (leaysgur)
- 6ee2d59 oxfmt: Use `oxc_formatter` in js-in-xxx part (#18373) (leaysgur)
- 9788a96 oxlint,oxfmt: Add more native builds (#18853) (Boshen)

### 🐛 Bug Fixes

- 119348b oxfmt: Resolve relative -> absolute path for other usages (#19207) (leaysgur)
- 5f4cf30 oxfmt: Fix relative -> absolute path resolution with refactoring (#19202) (leaysgur)
- dc335d1 oxfmt: Temporarily disable the override for js-in-xxx (not ready yet) (#19043) (leaysgur)
- 5ea5bda oxfmt: Handle `isSingleJsxExpressionStatementInMarkdown()` check for js-in-md (#19042) (leaysgur)
- 9b205b3 formatter: Fallback to formatting when package.json sorting fails (#19097) (Boshen)
- f39c96c oxfmt: Do not override `babel-ts` for now (#19030) (leaysgur)
- ef5bfab oxfmt: Workaround Node.js ThreadsafeFunction cleanup race condition (#18980) (Boshen)

### ⚡ Performance

- 467724f oxfmt: Collect glob paths in parallel (#19209) (leaysgur)
- 61e0efa oxfmt: Use RwLock instead of Mutex for TSFN handles (#18888) (Boshen)

## [0.28.0] - 2026-02-02

### 🚀 Features

- ee30de9 oxfmt: Add config migration from biome (#18638) (Luca Fischer)

### 🐛 Bug Fixes

- e754b18 oxfmt/migrate-prettier: Set `experimentalSortPackagejson: false` by default (#18831) (leaysgur)
- 34ee194 formatter: Tailwindcss sorting doesn't work for object property keys (#18773) (Dunqing)
- 48f1e35 oxfmt: Prevent ThreadsafeFunction crash on Node.js exit (#18723) (Boshen)
- c3d05c1 formatter,oxfmt: Handle CRLF with embedded formatting (#18686) (leaysgur)
- ac1ff4e oxfmt: Use `empty_line` IR for empty xxx-in-js line (#18623) (leaysgur)
- 8f76900 oxfmt: Dedent xxx-in-js templates before calling prettier (#18622) (leaysgur)
- 6b726ef oxfmt: Trim whitespace only xxx-in-js templates (#18621) (leaysgur)

## [0.27.0] - 2026-01-26

### 🚀 Features

- d71c15d oxfmt: Enable tailwind sort inside xxx-in-js (#18417) (leaysgur)
- 52b5003 formatter,oxfmt: Support Angular `@Component({ template, styles })` (#18324) (leaysgur)

### 🐛 Bug Fixes

- 224140c oxfmt: Canonicalize `..` component in config path (#18570) (leaysgur)
- 7e6c15b oxfmt: Increase Tailwind CSS test timeout for Windows CI (#18339) (Boshen)

### ⚡ Performance

- b2df8fb oxfmt: Enable tailwind plugin only for relevant parser (#18418) (leaysgur)

## [0.26.0] - 2026-01-19

### 🐛 Bug Fixes

- 864b4ab oxfmt: Use `format_config` for `external_options` override (#18252) (leaysgur)
- 90ce4b7 oxfmt: Restore `customGroups` handling lost (#18243) (leaysgur)

## [0.25.0] - 2026-01-19

### 🚀 Features

- a95b9bb oxfmt: Support oxfmtrc `overrides` config (#18068) (leaysgur)
- 984d5c1 oxfmt/sort-imports: Support `options.customGroups` (#17576) (nilptr)
- fd2c792 formatter: Support css prop, styled jsx, and member/computed `styled.tags` (#17990) (magic-akari)
- 361a8f1 oxfmt: Upgrade `prettier` to 3.8.0 (#18024) (Dunqing)
- 873c683 oxfmt: Add more tracing logs (#18015) (Yuji Sugiura)
- cc3e74b oxfmt: Add Prettier specific fields in `Oxfmtrc` (#17981) (leaysgur)
- 6ffe315 oxfmt: Add more `Oxfmtrc` fields description (#17979) (leaysgur)

### 🐛 Bug Fixes

- 2a397f8 oxlint/lsp: Don't send `workspace/diagnostic/refresh` notification on watched file changes (#17885) (Sysix)
- efacb13 oxfmt: Do not wrap with `block_indent()` if `format_embedded` fails (#17975) (leaysgur)
- 9d0f551 oxfmt: Do not panic with subdirectry and config (#17955) (leaysgur)
- 9d96cc6 oxfmt: Use `std(out/err)._handle.setBlocking(true)` to handle `WouldBlock` error in Rust (#17950) (leaysgur)

## [0.24.0] - 2026-01-12

### 🚀 Features

- 2e03ebf oxfmt/lsp: Use `SourceFormatter` to support non-JS files and napi features (#17655) (leaysgur)
- 623f7eb oxfmt/sort_package_json: Use `options.sort_scripts` (#17740) (leaysgur)
- 86c0168 oxfmt/sort_package_json: Handle `oxfmtrc.sort_scripts` option (#17738) (leaysgur)
- 256636a oxfmt/lsp: Add `.editorconfig` to `get_watcher_patterns` (#17694) (leaysgur)
- 3f3db39 oxfmt/lsp: Use `ConfigResolver` to align with CLI (#17654) (leaysgur)

### 🐛 Bug Fixes

- 9e89389 formatter/tailwindcss: Nested class string doesn't respect `singleQuote: true` (#17838) (Dunqing)
- f0cedd4 formatter/tailwindcss: Class name is broken after sorting when its contains single quotes with `singleQuote: true` (#17790) (Dunqing)
- 1864142 oxfmt/tailwindcss: Bundle `prettier/plugins/*` (#17782) (leaysgur)
- 3a9d43b oxfmt: Ignore explicit positional path which is ignored by directory (#17732) (leaysgur)
- 0563217 formatter: Classes will be stripped out when both `experimentalTailwindcss` and `experimentalSortImports` are enabled (#17726) (Dunqing)

### 📚 Documentation

- 62b7a01 formatter: Clarify `experimentalTailwindcss` configuration comments (#17898) (Dunqing)

## [0.23.0] - 2026-01-06

### 🚀 Features

- a19cc93 oxfmt: Add debug logging to oxfmt LSP to troubleshoot resolved options at runtime (#17695) (Nicholas Rayburn)

### 🐛 Bug Fixes

- dcfdd41 formatter: Should not set up tailwindcss callback when no tailwindcss configuration is set (#17696) (Dunqing)

## [0.22.0] - 2026-01-05

### 🚀 Features

- 8fd4ea9 oxfmt: `options.embeddedLanguageFormatting` is now `"auto"` by default (#17649) (leaysgur)

### 🐛 Bug Fixes

- 174375d oxfmt,oxlint: Disable mimalloc for 32-bit Arm targets (#17473) (Yaksh Bariya)

### ⚡ Performance

- abb28dc oxfmt: Turn of pretty print from sort-package-json (#17452) (Boshen)

## [0.21.0] - 2025-12-29

### 🚀 Features

- 4df8063 oxfmt: Respect `.gitignore` in sub directries (#17352) (leaysgur)

### 🐛 Bug Fixes

- c6690d1 rust: Remove unsupported tokio io-std feature for WASM compatibility (#17311) (Boshen)

## [0.20.0] - 2025-12-22

### 🚀 Features

- 97a02d1 oxfmt: Add `insertFinalNewline` option (#17251) (leaysgur)
- a3f3c58 oxfmt: Support TOML(v1.0 only) files (#17113) (leaysgur)

### 🐛 Bug Fixes

- 7b810f4 oxfmt: Use correct root dir with ignore and overrides for nested cwd (#17244) (leaysgur)
- cdb80d4 oxfmt: Resolve `.editorconfig` root dir from `cwd` (#17093) (leaysgur)

## [0.19.0] - 2025-12-19

### 🚀 Features

- 15dfb55 oxfmt: Respect single nearest `.editorconfig` (#17043) (leaysgur)
- 8c33ff4 oxfmt: Expose Node.js API: `format(fileName, sourceText, options?)` (#16939) (leaysgur)

### 🐛 Bug Fixes

- d340c87 oxfmt: Update api `FormatOptions` type with `& Record<string, unknown>` (#17036) (leaysgur)
- 827a256 oxfmt: Place ignorePatterns at bottom of JSON in --migrate prettier (#16926) (Boshen)

## [0.18.0] - 2025-12-15

### 🚀 Features

- 5e3ceb8 oxfmt: Support `oxfmt --stdin-filepath` (#16868) (leaysgur)
- d4c0bb7 oxfmt: Support `oxfmt --migrate prettier` (JS side) (#16773) (leaysgur)
- 2b9c3fe oxfmt: Support `oxfmt --migrate [prettier]` (Rust side) (#16771) (leaysgur)
- 47c8710 oxfmt: Arrange cli mode and update help (#16728) (leaysgur)
- 559eff1 oxfmt: Support `oxfmt --init` (#16720) (leaysgur)
- 28e0682 oxfmt: Enable experimental `package.json` sorting by default (#16593) (leaysgur)
- feffe48 oxfmt: Trace which files are being formatted via `OXC_LOG=debug` (#16627) (Boshen)

### 🐛 Bug Fixes

- bc2e0f8 oxfmt: Report `exitCode` correctly (#16770) (leaysgur)
- d719988 oxfmt: Make Rust CLI as just formatting CLI (#16768) (leaysgur)
- 2577814 oxfmt: Remove `jsonc` parser override for `(j|t)sconfig(.*)?.json` (#16762) (leaysgur)
- 02f59ba oxfmt: Always respect ignored files even specified (#16632) (leaysgur)
- 37c1a06 oxfmt: Exclude lock files to be formatted (#16629) (leaysgur)

### ⚡ Performance

- 10b4f9f oxfmt: Make time measurement conditional (#16634) (Boshen)
- 6f3aaba oxfmt: Use `worker_threads` by `tinypool` for prettier formatting (#16618) (leaysgur)

## [0.17.0] - 2025-12-08

### 🚀 Features

- 3184f17 oxfmt: Pass filepath field to prettier formatting (#16591) (Yuji Sugiura)
- 7bb3304 oxfmt: Pass populated config to prettier formatting (#16584) (leaysgur)
- 69f84d2 oxfmt: Pass raw config to prettier formatting (#16582) (leaysgur)
- a83a2ec oxfmt: Expose `setupConfig(configJSON: string)` napi callback (#16579) (leaysgur)
- af76b0e oxfmt: Support formatting HTML, YAML, GraphQL, Handlerbars, Markdown, CSS files (#16524) (leaysgur)
- 66b64ef oxfmt: Support formatting JSON files (#16523) (leaysgur)
- 4767926 oxfmt: Prepare non-js/ts file support with prettier (#16480) (leaysgur)
- 2b4ce5d oxfmt: Use dedicated `format_by_xxx_formatter` method by `SourceType` (#16417) (leaysgur)
- 0867d2f oxfmt: Set up JS `formatFile()` function for Rust via napi (#16415) (leaysgur)
- b6feb66 oxfmt: Rename `embedded.ts` with preparing `formatFile()` function (#16414) (leaysgur)
- dd2cb62 oxfmt: Not error on explicit `--write` flag used (#16376) (leaysgur)

## [0.16.0] - 2025-12-01

### 🚀 Features

- 116e0d1 website: Auto generate oxfmt docs (#15985) (Boshen)

### 🐛 Bug Fixes

- 0faa978 oxfmt: JsFormatEmbeddedCb types (#16324) (Brooooooklyn)
- 653fa6c oxlint/oxfmt/lsp: Tell client the real tool name & version (#16212) (Sysix)
- 38b7bc4 oxfmt: Make no-napi build work (#16134) (leaysgur)
- 14b0a6a oxfmt: Fix JS-ish file detection (#16092) (leaysgur)

## [0.15.0] - 2025-11-24

### 🚀 Features

- f9a502c oxfmt: `oxfmt --lsp` support (#15765) (leaysgur)

## [0.14.0] - 2025-11-17

### 🚀 Features

- 99823ad oxfmt: Print nothing for default(write) mode (#15583) (leaysgur)

### ⚡ Performance

- d99a83f oxfmt: Use simdutf8 based read_to_string (#15614) (leaysgur)

### 📚 Documentation

- 3d15805 linter: Reformat doc comments (#15670) (overlookmotel)

## [0.12.0] - 2025-11-10

### 🚀 Features

- 3251000 oxfmt: Use `prettier` directly and bundle `prettier` (#15544) (Dunqing)
- 7b1e6f3 apps: Add pure rust binaries and release to github (#15469) (Boshen)
- 33ad374 oxfmt: Disable embedded formatting by default for alpha (#15402) (leaysgur)

### ⚡ Performance

- a6808a0 oxfmt: Use `AllocatorPool` to reuse allocator between threads (#15412) (leaysgur)


## [0.10.0] - 2025-11-04

### 🚀 Features

- b77f254 oxfmt,formatter: Support `embeddedLanguageFormatting` option (#15216) (leaysgur)
- 898d6fe oxfmt: Add embedded language formatting with Prettier integration (#14820) (Boshen)

### 🐛 Bug Fixes

- daacf85 oxfmt: Release build fails (#15262) (Dunqing)
- f5d0348 oxfmt: Sync `dependencies` with `npm/oxfmt` and `apps/oxfmt` (#15261) (leaysgur)

### 🚜 Refactor

- 27b4f36 diagnostic: Remove `path` from sender (#15130) (camc314)


## [0.9.0] - 2025-10-30

### 🚜 Refactor

- 5de99c2 formatter: Export unified way to get_parse_options (#15027) (leaysgur)

### 💼 Other

- aceff66 oxfmt: V0.9.0 (#15088) (Boshen)



## [0.8.0] - 2025-10-22

### 🚀 Features

- 006708d oxfmt: Support `ignorePatterns` in oxfmtrc (#14875) (leaysgur)


## [0.7.0] - 2025-10-21

### 🚀 Features

- 6dfcd80 oxfmt: Search both .json and .jsonc config file (#14848) (leaysgur)

### 🐛 Bug Fixes

- 7a420a1 oxfmt: Handle `.d.ts` file correctly (#14835) (leaysgur)

### 🚜 Refactor

- 6fa7420 oxfmt: Use custom ignore builder (#14850) (leaysgur)


## [0.6.0] - 2025-10-20

### 🚀 Features

- 7f91a26 oxfmt: Handle ignoring files (#14798) (leaysgur)
- 199a2c6 oxfmt: Support `--with-node-modules` option (#14713) (leaysgur)
- 26c5f5a oxfmt: Ignore VCS directories by default (#14616) (leaysgur)
- fec2ed9 oxfmt: Use Prettier style config key and value (#14612) (leaysgur)
- 1b58521 oxfmt,language_server: Enable JSX for all JS source type (#14605) (leaysgur)

### 🐛 Bug Fixes

- ef02760 oxfmt: Handle relative path starts with dot (#14708) (leaysgur)
- ee37f5d oxfmt: Handle default cwd correctly (#14704) (leaysgur)
- 0961c3a oxlint,oxfmt: Skip traversing `.git` directories (#14590) (Boshen)

### 🚜 Refactor

- b7926f3 oxfmt: Update CLI --help details (#14796) (leaysgur)
- 173168b oxfmt: Refactor walk.rs and format.rs relationship (#14795) (leaysgur)
- aea9d79 oxfmt: Pass `PathBuf` from walk.rs to service.rs (#14716) (leaysgur)

### 🧪 Testing

- 7c42ea0 oxfmt: Remove args from snapshot file name (#14800) (leaysgur)


## [0.5.0] - 2025-10-14

### 🚀 Features

- 51ddfa8 oxfmt: Support `.oxfmtrc.json(c)` config file (#14398) (leaysgur)

### 🐛 Bug Fixes

- 0f19be0 oxfmt: Normalize path delimiter on Windows (#14463) (leaysgur)



## [0.3.0] - 2025-09-19

### 🐛 Bug Fixes

- 55775ce oxfmt: Fix up the half-finished lines (#13840) (leaysgur)

### ⚡ Performance

- 59db021 oxfmt: Walk and format at the same time (#13838) (leaysgur)


## [0.2.0] - 2025-09-16

### 💥 BREAKING CHANGES

- d90bebc oxfmt: [**BREAKING**] Change default behavior more `cargo fmt` like (#13794) (leaysgur)

### 🧪 Testing

- afa2297 oxfmt: Fix failing tests on Windows (#13801) (leaysgur)
- 5fbffcf oxfmt: Enable changing `cwd` during tests (#13797) (leaysgur)


## [0.1.0] - 2025-09-12

### 🚀 Features

- 1d72f8b oxfmt: Support --no-error-on-unmatched-pattern (#13671) (leaysgur)

### 🐛 Bug Fixes

- d6628bf oxfmt: Print sorted output (#13709) (leaysgur)
- 056f6de oxfmt: Set preserve_parens: false to prevent panic (#13666) (leaysgur)

### 🚜 Refactor

- 6b74078 formatter: Move `is_supported_source_type` to `oxc_formatter` crate (#13702) (Sysix)

### 🧪 Testing

- 83d735b oxfmt: Use normalized path separator (#13726) (leaysgur)
- 289ef9b oxfmt: Add tests setup (#13684) (leaysgur)



