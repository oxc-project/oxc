# Changelog

All notable changes to this package will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0).

## [0.85.0] - 2026-12-28

### 🐛 Bug Fixes

- fe22095 oxfmt: Report an error when Tailwind CSS class sorting fails (#32500) (Yuji Sugiura)
- 3648a70 formatter_htmlish: Keep elements in a block or an Astro expression inline in an SVG `<text>` (#32158) (Yuji Sugiura)

### 📚 Documentation

- 7cfa455 formatter_htmlish: Note prettier/prettier#20710 for hugs with glued text (#32086) (Yuji Sugiura)
- 3a770fc formatter_htmlish: Record why a Svelte `pre` holding markup prints as written (#31853) (Yuji Sugiura)

## [0.84.0] - 2026-12-21

### 💥 BREAKING CHANGES

- d970b18 oxfmt: [**BREAKING**] Format `.svelte` natively (#31593) (Yuji Sugiura)

### 🚀 Features

- 6a0d770 formatter_htmlish: Support `.svelte` files (#31592) (Yuji Sugiura)

### 🐛 Bug Fixes

- b55bf67 formatter_htmlish: Keep prettier-ignore targets and conditional comments whole (#31808) (Yuji Sugiura)
- bf6438d formatter_htmlish: Print a prettier-ignore target's start tag as written (#31807) (Yuji Sugiura)
- ac17bed formatter_htmlish: Keep a Svelte `<script>` end tag whole, trim a fragment edge past a block that may render nothing (#31802) (Yuji Sugiura)
- e41741f formatter_htmlish: Keep the whitespace Svelte renders next to blocks, snippets and a `<pre>`'s first line break (#31797) (Yuji Sugiura)
- 0d3ba58 formatter_htmlish,oxfmt: Parse embedded JS as an ES module where its reader runs it as one (#31794) (Yuji Sugiura)
- e3bd2e0 formatter_htmlish: Print Svelte hidden tags' braces once and take a shorthand in parens in one pass (#31789) (Yuji Sugiura)
- 9d78176 formatter_htmlish,formatter: Lay out markup in an Astro `{}` in parens as JSX's in every `compressHTML` mode (#31787) (Yuji Sugiura)
- adbd1e3 formatter_htmlish,formatter: Follow `jsxSingleQuote` for the attributes htmlish writes in an Astro `jsx` template (#31608) (Yuji Sugiura)
- d0a48f3 formatter_htmlish,formatter: Astro start-tag comments, custom element classes, and whitespace that renders (#31600) (Yuji Sugiura)
- 3e14cc1 formatter_htmlish,formatter,oxfmt: Resolve the htmlish known issues (#31467) (Yuji Sugiura)
- 11cbda8 formatter_htmlish,oxfmt: Lay out hugged interpolations by one rule across dialects (#31465) (Yuji Sugiura)

## [0.83.0] - 2026-12-14

### 💥 BREAKING CHANGES

- 753cafc oxfmt: [**BREAKING**] Format `.astro` natively (#31008) (Yuji Sugiura)

### 🚀 Features

- 2d89f54 formatter/htmlish: Print a part its compiler rejects as written, Astro's too (#31106) (Yuji Sugiura)
- c01018f formatter/htmlish: Format Astro files (#30915) (Yuji Sugiura)

### 🐛 Bug Fixes

- 61686aa formatter_htmlish,oxfmt: Fail the format on JS errors in Astro `{}` (#31304) (Yuji Sugiura)
- 19123e2 formatter_core,formatter: Keep the escape of a `${` split across embedded texts (#31296) (Yuji Sugiura)
- 0f0a272 formatter_htmlish,oxfmt: Keep a `class`'s whitespace under `sortTailwindcss.preserveWhitespace` (#31110) (Yuji Sugiura)
- 5412323 formatter_htmlish: Keep Astro's line break after `<pre>` before a `{}`, and a user element named as the host's children (#31109) (Yuji Sugiura)
- f8d1f86 formatter_htmlish: Keep an element of glued comments on one line where Prettier breaks its items (#31108) (Yuji Sugiura)
- aec1dc9 formatter_htmlish: Stop growing whitespace before an i18n element's borrowed end marker (#31002) (Yuji Sugiura)
- 8fd6fc2 formatter_core,formatter_htmlish,formatter_markdown,oxfmt: Take no indention on an empty line after a literal line, and resume a markdown `<script>` body's text at its column (#30941) (Yuji Sugiura)

### 📚 Documentation

- 29ef71b formatter: Put oxc's rules before Prettier and slim down FORMATTER_POLICY (#31313) (Yuji Sugiura)
- 0423d00 formatter: Trim restated code and stale facts from AGENTS.md files (#31161) (Yuji Sugiura)
- cac6bf7 formatter_htmlish,oxfmt: Record two Astro divergences, and name Angular's oracle and its promise across releases (#31111) (Yuji Sugiura)

## [0.82.0] - 2026-12-07

### 🚀 Features

- 5865752 formatter,formatter_htmlish/angular: Print every pipe expr in `oxc_formatter` (#30712) (Yuji Sugiura)
- 258e01d formatter_htmlish/angular: Format `@defer`'s `when` expressions and `viewport` options (#30618) (Yuji Sugiura)

### 🐛 Bug Fixes

- 0614a09 formatter_htmlish: Print a `prettier-ignore`d self-closing element as written when its parent borrows its end (#30918) (Yuji Sugiura)
- 191f00c formatter_htmlish: Print a `<script>` / `<style>` body that does not format as written, its lines untouched (#30798) (Yuji Sugiura)
- 1399a21 formatter_htmlish/angular: Break before the word glued to an Angular ICU expression (#30773) (Yuji Sugiura)
- 8f385df formatter_htmlish/angular: Keep an Angular ICU expression glued to its neighbors, lending no tag marker (#30772) (Yuji Sugiura)
- 340cf93 formatter_htmlish/angular: Break as-written block parameters by their lines' summed width (#30609) (Yuji Sugiura)
- 3fd7afa formatter_htmlish/angular: Format the tags of an `i18n` element, keeping its content as written (#30603) (Yuji Sugiura)

### ⚡ Performance

- b995f05 formatter: Optimize `normalize_newlines` (#30807) (overlookmotel)
- 3a19e81 formatter: Do not copy source text into the arena in non-JS formatters (#30492) (overlookmotel)

## [0.81.0] - 2026-11-30

### 💥 BREAKING CHANGES

- 836f56d oxfmt: [**BREAKING**] Format `parser:angular` files by `oxc_formatter_htmlish` (#29885) (Yuji Sugiura)

### 🚀 Features

- 0a06514 formatter_htmlish/angular: Format nested pipes (#29921) (Yuji Sugiura)

### 🐛 Bug Fixes

- 58b07b7 formatter_htmlish/angular: Keep a block's markers glued when its body's edge is whitespace-only text (#30252) (oxc-captain[bot])
- b54b83c formatter_htmlish: Keep a `{{ }}` holding a reference to a quote as written (#30211) (Yuji Sugiura)
- 0ec0e12 formatter,formatter_htmlish/angular: Break a conditional before a pipe with its closing paren (#30206) (Yuji Sugiura)
- 16c3d72 formatter_htmlish/angular: Lay out a nested pipe's parens as JS does a binary's (#30201) (Yuji Sugiura)
- 9343247 formatter_htmlish: Break `{{ }}` only when it does not fit on its own (#30157) (Yuji Sugiura)
- b172afc formatter_htmlish/angular: Keep a block glued when only whitespace-only text is outside it (#30154) (Yuji Sugiura)
- 0676278 formatter_htmlish/angular: Keep `)` after time param of `@placeholder|loading` (#30151) (Yuji Sugiura)
- e7ed925 formatter_htmlish: Respect html-in-js placeholders in `<script type="text/html">` (#29936) (Yuji Sugiura)
- f35d090 formatter_htmlish/angular: Hug lone expression with alias in directive (#29924) (Yuji Sugiura)
- 60ccf19 formatter_htmlish/angular: Indent the pipes of a binding whose code is a pipe in parens (#29923) (Yuji Sugiura)
- 558c03c formatter_htmlish/angular: Format `@let` name even with `embeddedLanguageFormatting: off` (#29887) (Yuji Sugiura)

### ⚡ Performance

- 11baabc formatter_htmlish: Print tags as written as source slices (#30317) (Yuji Sugiura)
- 88560b8 formatter_htmlish: Write a child without a leading separator in one group (#30316) (Yuji Sugiura)
- a70f708 formatter_htmlish: Skip the attribute group of a tag without attributes (#30315) (Yuji Sugiura)
- c6c5d8a formatter_htmlish: Write one-word texts without a fill (#30314) (Yuji Sugiura)

### 📚 Documentation

- 32fdfc1 formatter_core: Reframe comment placement as MUST meaning rules and best-effort position (#30449) (Yuji Sugiura)
- 653c7a2 oxfmt: Name interpolation-in-broken-parent for Vue and Angular alike (#30207) (Yuji Sugiura)
- cc7fb97 formatter_htmlish: Note what Angular reads of a template (#30202) (Yuji Sugiura)
- a9f4e04 formatter_htmlish: Note `</script` escape in `<script>` body (#29934) (Yuji Sugiura)
- 2fb0104 formatter_htmlish,oxfmt: Sync comments with the native Angular route (#29888) (Yuji Sugiura)

## [0.80.0] - 2026-11-23

### 🚀 Features

- d3af78a formatter_htmlish/angular: Support Tailwind class sorting (#29737) (leaysgur)
- 0fe3d0c formatter_htmlish/angular: Format template JS expressions (#29726) (leaysgur)
- ae32aed formatter_htmlish/angular: Implement printer w/o JS expressions (#29657) (leaysgur)

### 🐛 Bug Fixes

- f1816d8 formatter_htmlish: Count a blank line after unclosed element (#29881) (leaysgur)
- 5952610 formatter_htmlish/angular: Do not break a parent for ICU (#29874) (leaysgur)
- 596c70d formatter_htmlish/angular: Break as-written block parameters (#29873) (leaysgur)
- 1fb897f formatter_htmlish: Keep blank lines before borrowed `}}` when preserved (#29872) (leaysgur)

## [0.79.0] - 2026-11-16

### 🐛 Bug Fixes

- d41ed14 formatter: Keep the `;` of a lone statement in a Vue event handler (#29354) (leaysgur)
- 16b84d3 formatter/htmlish: Print CDATA sections as nodes of their own (#29348) (leaysgur)
- 79064df formatter_htmlish/angular: Keep block params, ignore whole block (#29258) (leaysgur)
- 4d50307 formatter_htmlish: Keep attrs holding character reference (#29257) (leaysgur)
- bed54ab formatter_htmlish: Keep whitespace as written only between two CJ characters (#29171) (leaysgur)
- a3660bb formatter_htmlish: Keep empty comment only element as-is (#29159) (leaysgur)
- 49b832a formatter_htmlish/vue: Preserve `v-for` alias holding `in|of` (#29156) (leaysgur)

### 📚 Documentation

- 9660ce4 oxfmt: Update htmlish and oxfmt divergences (#29334) (leaysgur)

## [0.78.0] - 2026-11-09

### ⚡ Performance

- dde9c5c formatter_htmlish: Skip `</script` escape if possible (#29078) (leaysgur)

### 📚 Documentation

- eb2eb2d formatter_htmlish: Cover block elements in `DIVERGENCES.md#interpolation-element-as-text` (#28901) (leaysgur)

## [0.77.0] - 2026-11-06

### 💥 BREAKING CHANGES

- 00d1a67 oxfmt: [**BREAKING**] Format `parser:vue` files by `oxc_formatter_htmlish` (#28848) (leaysgur)

### 🚀 Features

- 9a81e58 formatter_htmlish: Format Vue templates (#28847) (leaysgur)

### 🐛 Bug Fixes

- 4d4104d formatter_htmlish: Preserve `doctype` case in embedded (#28797) (leaysgur)

## [0.76.0] - 2026-11-02

### 💥 BREAKING CHANGES

- 296623d oxfmt: [**BREAKING**] Format `parser:html` files by `oxc_formatter_htmlish` (#28273) (Yuji Sugiura)

### 🚀 Features

- 336b2c1 oxfmt: Support html-in-js templates closing a dynamic tag name (#28389) (Yuji Sugiura)
- 0a42af6 formatter_htmlish: Format end tags of omitted `html`, `head` and `body` (#28388) (Yuji Sugiura)
- 44d8c2b formatter_htmlish: Implement HTML-ish formatter `Html` variant (#28272) (Yuji Sugiura)

### 🐛 Bug Fixes

- fef809a formatter_htmlish: Handle XHTML (#28703) (leaysgur)
- f3dd201 formatter_htmlish: Keep SVG text under `xml:space="preserve"` as written (#28382) (Yuji Sugiura)

### ⚡ Performance

- 7cd46cb formatter_htmlish: Search script end tags by `<` in embedded (#28704) (leaysgur)
- dce1485 formatter_htmlish: Skip escaping attr values without the chosen quote (#28700) (leaysgur)
- ceb26be formatter_htmlish: Use `char` to escape attr quotes (#28697) (leaysgur)

### 📚 Documentation

- 7f18c20 formatter_htmlish: Note `class` and `srcset` are formatted with `embeddedLanguageFormatting: off` (#28465) (Yuji Sugiura)
- 01ed68a oxfmt,formatter_htmlish,formatter: Clean up behavior comments (#28384) (Yuji Sugiura)

