# Changelog

All notable changes to this package will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0).

## [0.85.0] - 2026-12-28

### 🐛 Bug Fixes

- fe22095 oxfmt: Report an error when Tailwind CSS class sorting fails (#32500) (Yuji Sugiura)
- 58686e5 formatter_css: Keep an own-line comment after a key's `:` on its line (#32498) (Yuji Sugiura)
- ddae5c7 formatter_css: Keep `*` names, numbers glued to `${}` and comments (#32495) (Yuji Sugiura)
- 2e7880c formatter_css: Bump oxc-css-parser to 0.0.30, and keep a rule with a `${}` attribute name a rule (#32224) (Yuji Sugiura)

## [0.84.0] - 2026-12-21

No significant changes.

## [0.83.0] - 2026-12-14

### 💥 BREAKING CHANGES

- 753cafc oxfmt: [**BREAKING**] Format `.astro` natively (#31008) (Yuji Sugiura)

### 🐛 Bug Fixes

- c2e5a08 formatter_css: Keep an unquoted url's escaped or non-ASCII tail, and indent an operand after a `//` (#31156) (Yuji Sugiura)
- 086a1ac formatter_css: Bump oxc-css-parser to 0.0.28, and keep a sign glued after a comment an operator (#31154) (Yuji Sugiura)
- b5bdd82 formatter_css: Space a comment as an element of the value, and keep the comments before a name's or key's `:` (#31138) (Yuji Sugiura)
- 559d40f formatter_css: Keep a comment before a closer inside it (#31126) (Yuji Sugiura)
- 9731c38 formatter_css/scss: Print a comment inside an interpolation once, inside its braces (#31119) (Yuji Sugiura)

### ⚡ Performance

- 7e930dc formatter_css: Bump oxc-css-parser to 0.0.29, and read raw text from the source (#31159) (Yuji Sugiura)

### 📚 Documentation

- 29ef71b formatter: Put oxc's rules before Prettier and slim down FORMATTER_POLICY (#31313) (Yuji Sugiura)
- 0423d00 formatter: Trim restated code and stale facts from AGENTS.md files (#31161) (Yuji Sugiura)

## [0.82.0] - 2026-12-07

### 🐛 Bug Fixes

- ad24f9d formatter_css/less: Print a raw Less variable value verbatim (#30663) (Yuji Sugiura)

### ⚡ Performance

- b995f05 formatter: Optimize `normalize_newlines` (#30807) (overlookmotel)
- 3a19e81 formatter: Do not copy source text into the arena in non-JS formatters (#30492) (overlookmotel)

## [0.81.0] - 2026-11-30

### 🐛 Bug Fixes

- 376a30c formatter_css: Assert in debug builds that no comment is left unclaimed (#30550) (Yuji Sugiura)
- 4a7dc86 formatter_css: Claim comments at five positions that dropped or moved them (#30546) (Yuji Sugiura)
- 9fb1043 formatter_css: Print a comment inside `!important` after it, and keep a mixin call's tail comment (#30528) (Yuji Sugiura)
- b944f13 formatter_css: Keep the content after a block comment ending its line on the next line (#30452) (Yuji Sugiura)
- 68fdb4c formatter_css: Bump oxc-css-parser to 0.0.24 and keep SCSS at-rule names and the Less keyword `-` as written (#30395) (Yuji Sugiura)
- 6995724 formatter_css: Make `/` spacing symmetric and space math-function operators (#30392) (Yuji Sugiura)
- a6dbdae formatter_css: Space block comments around a declaration's `:` as in a media feature (#30312) (Yuji Sugiura)
- 5d44160 formatter_css: Print a commented `@import` prelude as an uncommented one (#30309) (Yuji Sugiura)
- 570f5bc formatter_css: Print a commented `@media` query as an uncommented one (#30308) (Yuji Sugiura)
- f7d158d formatter_css: Print a commented `@supports` declaration as in a rule (#30307) (Yuji Sugiura)
- 043c39c formatter_css: Keep comments around a Less `@import`'s options in place (#30304) (Yuji Sugiura)
- 328b70a formatter_css: Keep a comment before an at-rule prelude in front of it (#30245) (Yuji Sugiura)
- ed7a80a formatter_css: Print a commented `@supports` term like an uncommented one (#30244) (Yuji Sugiura)
- 1622c5f formatter_css: Print a commented `@layer` list like an uncommented one (#30236) (Yuji Sugiura)
- 4efe4a9 formatter_css: Print a commented `@media` feature as Prettier does (#30235) (Yuji Sugiura)
- 25113df formatter_css: Keep a commented at-rule prelude's strings and comments as written (#30229) (Yuji Sugiura)
- 0520d5d formatter,formatter_css: Keep strings as written in a css-in-js selector holding `${}` (#30227) (Yuji Sugiura)

### 📚 Documentation

- 29f6ea9 formatter: Reclassify comment divergences under the revised placement policy (#30450) (Yuji Sugiura)
- 32fdfc1 formatter_core: Reframe comment placement as MUST meaning rules and best-effort position (#30449) (Yuji Sugiura)
- c925a91 formatter_css: Merge the divergences sharing a rule (#30313) (Yuji Sugiura)
- ce03f24 formatter_css: Refer to divergences in the policy form and note the prelude comment flush (#30246) (Yuji Sugiura)

## [0.80.0] - 2026-11-23

### 🐛 Bug Fixes

- b373412 formatter_css: Preserve glued numbers (#29941) (leaysgur)

### 📚 Documentation

- c5790e2 formatter_css: Record multi-line value comment expanding its group as a divergence (#29950) (leaysgur)

## [0.79.0] - 2026-11-16

### 🚀 Features

- 292f216 oxfmt: Bump prettier to 3.10.1 (#29333) (leaysgur)

### 🐛 Bug Fixes

- f9f2385 formatter_css: Print `@supports selector()` like rule selector (#29343) (leaysgur)

## [0.77.0] - 2026-11-06

### 🐛 Bug Fixes

- 94fbef5 formatter_css: Treat comments in `style` attr as fill items (#28832) (leaysgur)
- e4a80f7 formatter_css: Normalize selectors inside `:deep`, `:slotted` and `:local` (#28805) (leaysgur)

## [0.76.0] - 2026-11-02

### 💥 BREAKING CHANGES

- 296623d oxfmt: [**BREAKING**] Format `parser:html` files by `oxc_formatter_htmlish` (#28273) (Yuji Sugiura)

### ⚡ Performance

- 633ee96 formatter_css: Use `u32` spans (#28708) (leaysgur)
- ff7c203 formatter_css: Avoid repeated scans and allocations in values (#28706) (leaysgur)

### 📚 Documentation

- 01ed68a oxfmt,formatter_htmlish,formatter: Clean up behavior comments (#28384) (Yuji Sugiura)
- a363c27 formatter_css,formatter_yaml: Point parser citations at AGENTS.md (#28466) (Yuji Sugiura)

## [0.75.0] - 2026-10-27

### ⚡ Performance

- 7948f0b formatter_core: Shrink `FormatElement` to 16B (#28012) (leaysgur)

## [0.74.0] - 2026-10-19

### 🐛 Bug Fixes

- 81c75e7 formatter/css: Keep glued css-in-js statement placeholders glued (#27814) (leaysgur)
- 5b2acb0 formatter_core: Report error position releative to CRLF source (#27777) (leaysgur)
- c78e80e formatter_core: Report parse error positions relative to the BOM-headed source (#27776) (leaysgur)

### ⚡ Performance

- e5fdc9c formatter_core: Write into one element stack through a concrete `Formatter` (#27559) (leaysgur)

## [0.73.0] - 2026-10-13

### 💥 BREAKING CHANGES

- c2e6d5f formatter_toml: [**BREAKING**] Add `oxc_formatter_toml` crate wrapping `oxc-toml` (#27365) (leaysgur)

### 🐛 Bug Fixes

- 76ec31b formatter_css: Support css-in-js placeholders in property names and conditions (#27640) (leaysgur)
- 99bb268 formatter_css: Keep css-in-js placeholder as media type (#27639) (leaysgur)
- 372849e formatter: Fix crash on css-in-js comment containing interpolation (#27638) (leaysgur)
- d730fdd formatter_core: Leave blank frontmatter without dispatcher (#27359) (leaysgur)

### 📚 Documentation

- 4a28c91 formatter_css: Clarify `missed-semicolon-accepted` divergence (#27433) (leaysgur)

## [0.72.0] - 2026-10-05

### 💥 BREAKING CHANGES

- e2c68b1 oxfmt: [**BREAKING**] Format `parser:markdown` files by `oxc_formatter_markdown` (#27256) (leaysgur)

### 🚀 Features

- b538e3c formatter_css: Parse embedded CSS as a block's contents (#27284) (leaysgur)

### 🐛 Bug Fixes

- e9ae2d8 formatter_css: Fix layouts found in mdn-content repo (css-in-md) (#27326) (leaysgur)
- 6c08f2a formatter_css: Apply the `url()` import exception to a lone comma group (#27288) (leaysgur)
- 1967302 formatter_css: Hug a spaced `ident (` only at the at-rule prelude head (#27283) (leaysgur)

### 📚 Documentation

- 51506c6 formatter_css: Record divergences found in mdn-content (css-in-md) (#27327) (leaysgur)

## [0.69.0] - 2026-09-21

### 📚 Documentation

- d8a716c formatter_css: Unify DIVERGENCES reference (#26749) (leaysgur)

## [0.68.0] - 2026-09-14

### 🚀 Features

- dc45cc3 formatter_test: Test Prettier dynamic snippet tests (#26469) (leaysgur)

### 🐛 Bug Fixes

- aef8b4a formatter_css: Handle less-test-suites failures (#26513) (leaysgur)

## [0.67.0] - 2026-09-07

### 🚀 Features

- 68e12ab formatter_css: Follow the oxc-css-parser's acceptance line (#26337) (leaysgur)

### 🐛 Bug Fixes

- 3d00a76 formatter_css: Keep comment inside important and simple-vars colon (#26370) (leaysgur)
- 172ddb6 formatter_css: Keep a same-line line comment on its line (#26321) (leaysgur)
- cafaf32 formatter_css: Never drop comments inside an at-rule prelude (#26320) (leaysgur)
- 534a0fe formatter_css: Keep a line comment on its comma's line (#26319) (leaysgur)
- 99cfd75 formatter_css: Hide raw comment printing API, use strcut instead (#26316) (leaysgur)
- 2028896 formatter_css: Preserve comments around SCSS/Less variable values (#26276) (leaysgur)
- 6752abc formatter_css: Keep leading comments before (#26272) (leaysgur)
- 3b054de formatter_graphql: Align comment printing after open `{` (#26271) (leaysgur)
- b3c287a formatter_css: Fix SCSS bracket list printing (#26270) (leaysgur)
- bac770a formatter_css: Preserve comment in SCSS paren comma list (#26269) (leaysgur)
- c7b57ef formatter_css: Print SCSS map consisntent with and without comment (#26268) (leaysgur)
- 063e2b6 formatter_css: Preserve trailing comma in single-item scss lists (#26245) (leaysgur)

### 📚 Documentation

- 4fabdcc formatter,formatter_css,formatter_graphql,formatter_yaml: Update DIVERGENCES.md (#26267) (leaysgur)

## [0.66.0] - 2026-08-31

### 🚀 Features

- 1fb37b6 formatter/css: Format declaration-shaped raw-prelude rules (postcss nested config blocks) (#26194) (leaysgur)

### 🐛 Bug Fixes

- 57e8e22 formatter_css: Space a folded sign after a call in Less operations (#26134) (leaysgur)

### 📚 Documentation

- 181953b oxfmt,formatter_core,formatter,formatter_yaml,formatter_css,formatter_graphql: Extract `DIVERGENCES.md` out from `AGENTS.md` (#26121) (leaysgur)

## [0.64.0] - 2026-08-18

### 🐛 Bug Fixes

- 5c0a5ff formatter_css: Fill own-line block comments inside space-separated values (#25578) (leaysgur)
- 53debfa formatter_css: Keep trailing comma and indent after comment-preceded last map value (#25577) (leaysgur)
- 40d38a0 formatter_css: Keep multi value function args intact after leading comment (#25518) (leaysgur)

## [0.63.0] - 2026-08-10

### 🚀 Features

- fd02a89 oxfmt: Dispatch yaml-in-css(frontmatter) to `oxc_formatter_yaml` (#25336) (leaysgur)

### 🐛 Bug Fixes

- 2eaede9 formatter_core: Unify leading-BOM handlings (#25340) (leaysgur)
- e23dccf formatter_css: Bump oxc-css-parser to accept unknown at-rule with interpolated (#25277) (leaysgur)

## [0.62.0] - 2026-08-03

### 🐛 Bug Fixes

- 68146bd formatter_css: Preserve glued plugin words in grid values (#25225) (leaysgur)
- dd28596 formatter_css: Bump oxc-css-parser for substituted at-rule preludes (#25104) (leaysgur)
- f56009a oxfmt: Correct prose about comment width in fits measurement (#25054) (leaysgur)

### ⚡ Performance

- b91d5a8 formatter_css,formatter_graphql,formatter_yaml,formatter_json: Pre alloc IR buffers (#25234) (leaysgur)

### 📚 Documentation

- eaa7c69 formatter_core: Extract FORMATTER_POLICY (#25233) (leaysgur)

## [0.61.0] - 2026-07-27

### 🐛 Bug Fixes

- 761a882 formatter_css: Keep leading `+` in An+B to enable idempotency check (#24973) (leaysgur)
- ae1a39b formatter_css: Align wrapped selector-arg indent (#24971) (leaysgur)
- fb34196 formatter_css: Keep non-ASCII strings with quotes (#24870) (leaysgur)
- 31783e9 formatter_css: Print nested SCSS map with consistent indent (#24789) (leaysgur)

### 📚 Documentation

- 69126a0 formatter_css,fomatter_graphql,formatter_yaml: Update AGENTS.md (#24821) (leaysgur)

## [0.60.0] - 2026-07-20

### 🐛 Bug Fixes

- 33e32d8 formatter_css: Use `line_suffix` for EOL line comment (#24580) (leaysgur)

## [0.59.0] - 2026-07-13

### 🚀 Features

- 3a7fe74 formatter_css: Update oxc-css-parser to 0.0.7 (#24434) (leaysgur)
- 0173cd3 formatter_css: Format Less :extend and merge props (#24358) (leaysgur)

### 🐛 Bug Fixes

- fcc28df formatter_css: Keep glued-braket-value tight (#24352) (leaysgur)
- eeabc4a formatter_css: Bail on EOF-recovered parse errors (#24282) (leaysgur)

## [0.58.0] - 2026-07-06

### 🚀 Features

- 4f4313e formatter_css: Update oxc-css-parser 0.0.5 (#24120) (leaysgur)
- e0b35a1 formatter_css: Update `oxc-css-parser@0.0.3` (#23974) (leaysgur)

### 🐛 Bug Fixes

- 9af3833 formatter_css: Make scss formatter consistent (#24207) (leaysgur)
- 46d7194 formatter_css: Use fill IR for `@forward` members (#24206) (leaysgur)
- e31038f formatter_css: Keep comment inside sass config list (#24205) (leaysgur)
- 9bf4b4a formatter_css: Align CSS output to Prettier 3.9.1 (#24100) (leaysgur)
- cd2452e formatter_css: Align SCSS output to Prettier 3.9.1 (#24097) (leaysgur)
- 4ee8745 formatter_css: Keep selector value contain line-break without breaking line (#24055) (leaysgur)
- 903ab6e formatter_css: Preserve newlines in css-in-js selector list (#23992) (leaysgur)

## [0.57.0] - 2026-06-29

### 💥 BREAKING CHANGES

- accbc49 oxfmt: [**BREAKING**] Format `parser:css,less,scss` files + css-in-js by `oxc_formatter_css` (#23321) (leaysgur)

### 🚀 Features

- dffa4b3 formatter_css: Implement `oxc_formatter_css` (#23320) (leaysgur)

### 🐛 Bug Fixes

- 67325ae formatter_css: Handle frontmatter language (#23819) (leaysgur)
- 48e2d78 formatter_css: Improve major prettier diffs (#23327) (leaysgur)

### 📚 Documentation

- b4d0dc9 oxfmt,formatter,formatter_css,formatter_core: Update AGENTS.md (#23814) (leaysgur)

