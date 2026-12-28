# Changelog

All notable changes to this package will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0).

## [0.85.0] - 2026-12-28

### 📚 Documentation

- 0cbac7a oxfmt: State how to skip Svelte and Astro files in the option descriptions (#32481) (Yuji Sugiura)
- 36f13e8 oxfmt: Correct the languages each option affects (#32242) (Yuji Sugiura)
- c47b341 oxfmt: Correct when `htmlWhitespaceSensitivity` applies to Astro (#31882) (Sonsu/이성수)

## [0.84.0] - 2026-12-21

### 💥 BREAKING CHANGES

- d970b18 oxfmt: [**BREAKING**] Format `.svelte` natively (#31593) (Yuji Sugiura)

## [0.83.0] - 2026-12-14

### 💥 BREAKING CHANGES

- 753cafc oxfmt: [**BREAKING**] Format `.astro` natively (#31008) (Yuji Sugiura)

## [0.82.0] - 2026-12-07

No significant changes.

## [0.81.0] - 2026-11-30

No significant changes.

## [0.80.0] - 2026-11-23

### 🚀 Features

- 42f62d6 formatter/sort_imports: Break ties for the same source by subgroup (#29817) (leaysgur)

## [0.73.0] - 2026-10-13

### 🚀 Features

- a495e82 oxfmt: Support `associations` config to specify language over filepath (#27437) (leaysgur)
- 5db28fa oxfmt: Support Astro via `prettier-plugin-astro@1.x` (#27386) (leaysgur)

### 📚 Documentation

- 408d87f oxfmt: Simplify oxfmtrc docs (#27432) (leaysgur)
- 902e188 oxfmt: Update how `embeddedLanguageFormatting` option works (#27362) (leaysgur)

## [0.67.0] - 2026-09-07

### 🛡️ Security

- 9a612d5 deps: Update npm packages (#26178) (renovate[bot])

## [0.64.0] - 2026-08-18

### 🚀 Features

- c07fe7c oxfmt: Support `experimentalOperatorPosition` (#25643) (leaysgur)

### 📚 Documentation

- fed6681 oxfmt: Skip expanding overrides options (#25572) (leaysgur)

## [0.62.0] - 2026-08-03

### 🐛 Bug Fixes

- e6e584b oxfmt: Type jsdoc. enum options (#25008) (leaysgur)

## [0.59.0] - 2026-07-13

### 🐛 Bug Fixes

- 415fe1e oxfmt: Error on ignorePatterns that cannot match files outside the config directory (#24286) (leaysgur)

## [0.55.0] - 2026-06-15

### 🚀 Features

- 9a2788b linter/unicorn: Implement `prefer-export-from` rule (#22935) (AliceLanniste)

## [0.54.0] - 2026-06-08

### 📚 Documentation

- dadafe3 oxlint, oxfmt: Mention migrate skills in npm READMEs (#22965) (Boshen)
- f88961a oxfmt: Annotate each config option with supported languages (#22953) (leaysgur)

## [0.52.0] - 2026-05-26

### 🚀 Features

- 16b8058 oxfmt: Support `vite-plus/resolveConfig` for vite.config.ts (#22454) (leaysgur)

## [0.50.0] - 2026-05-15

### 🐛 Bug Fixes

- 43b9978 formatter/sort_imports: Treat subpath imports as internal (#22440) (leaysgur)

## [0.49.0] - 2026-05-11

### 🚀 Features

- 6e8e818 oxfmt: Experimental .svelte support (#21700) (leaysgur)

## [0.45.0] - 2026-04-13

### 🐛 Bug Fixes

- 50c389b oxfmt: Support `.editorconfig` `quote_type` (#20989) (leaysgur)

## [0.44.0] - 2026-04-06

### 🐛 Bug Fixes

- dd2df87 npm: Export package.json for oxlint and oxfmt (#20784) (kazuya kawaguchi)
- 4216380 oxfmt: Support `.editorconfig` `tab_width` fallback (#20988) (leaysgur)

## [0.43.0] - 2026-03-30

### 🚀 Features

- 6ef440a oxfmt: Support bool for object style options (#20853) (leaysgur)

## [0.42.0] - 2026-03-24

### 🚀 Features

- 416865a formatter,oxfmt: Add doc comments for `JsdocConfig` (#20644) (leaysgur)
- 4fec907 formatter: Add JSDoc comment formatting support (#19828) (Dunqing)

## [0.40.0] - 2026-03-12

### 🐛 Bug Fixes

- bc20217 oxlint,oxfmt: Omit useless `| null` for `Option<T>` field from schema (#20273) (leaysgur)

## [0.36.0] - 2026-03-02

### 🐛 Bug Fixes

- 04e6223 npm: Add `preferUnplugged` for Yarn PnP compatibility (#19829) (Boshen)

### 📚 Documentation

- 2fa936f README.md: Map npm package links to npmx.dev (#19666) (Boshen)

## [0.35.0] - 2026-02-23

### 🚀 Features

- 984dc07 oxfmt: Strip `"experimental"SortXxx` prefix (#19567) (leaysgur)

## [0.34.0] - 2026-02-19

### 🐛 Bug Fixes

- 6c61b70 oxfmt: Fix outdated `sortImports.groups` doc comments (#19513) (leaysgur)

## [0.33.0] - 2026-02-16

### 💥 BREAKING CHANGES

- 9c34f72 formatter/sort_imports: [**BREAKING**] Report invalid group name with renaming `side-effect` > `side_effect` (#19416) (leaysgur)

### 🚀 Features

- 4baebef formatter/sort_imports: Support `{ newlinesBetween: bool }` inside `groups` (#19358) (leaysgur)
- d1c2fb6 formatter/sort_imports: Support `customGroups` attributes(`selector` and `modifiers`) (#19356) (leaysgur)

## [0.30.0] - 2026-02-10

### 🐛 Bug Fixes

- 1b2f354 ci: Add missing riscv64/s390x napi targets for oxfmt and oxlint (#19217) (Cameron)

## [0.29.0] - 2026-02-10

### 💥 BREAKING CHANGES

- 856a01f formatter/sort_imports: [**BREAKING**] Replace prefix match with glob pattern in `customGroups.elementNamePattern` (#19066) (leaysgur)

### 🚀 Features

- 6ee2d59 oxfmt: Use `oxc_formatter` in js-in-xxx part (#18373) (leaysgur)
- 9788a96 oxlint,oxfmt: Add more native builds (#18853) (Boshen)

## [0.27.0] - 2026-01-26

### 📚 Documentation

- 8ccd853 npm: Update package homepage URLs and add keywords (#18509) (Boshen)

## [0.26.0] - 2026-01-19

### 📚 Documentation

- 8a294d5 oxfmt, oxlint: Update logo (#18242) (Dunqing)

## [0.25.0] - 2026-01-19

### 🚀 Features

- a95b9bb oxfmt: Support oxfmtrc `overrides` config (#18068) (leaysgur)
- 984d5c1 oxfmt/sort-imports: Support `options.customGroups` (#17576) (nilptr)
- cc3e74b oxfmt: Add Prettier specific fields in `Oxfmtrc` (#17981) (leaysgur)
- 6ffe315 oxfmt: Add more `Oxfmtrc` fields description (#17979) (leaysgur)

## [0.24.0] - 2026-01-12

### 🚀 Features

- 86c0168 oxfmt/sort_package_json: Handle `oxfmtrc.sort_scripts` option (#17738) (leaysgur)

### 📚 Documentation

- 62b7a01 formatter: Clarify `experimentalTailwindcss` configuration comments (#17898) (Dunqing)

## [0.22.0] - 2026-01-05

### 💥 BREAKING CHANGES

- f7da875 oxlint: [**BREAKING**] Remove oxc_language_server binary (#17457) (Boshen)

### 🚀 Features

- 8fd4ea9 oxfmt: `options.embeddedLanguageFormatting` is now `"auto"` by default (#17649) (leaysgur)

## [0.21.0] - 2025-12-29

### 🐛 Bug Fixes

- 0a39cba oxfmt: Update wrong doc comment (#17288) (leaysgur)

## [0.20.0] - 2025-12-22

### 🚀 Features

- 97a02d1 oxfmt: Add `insertFinalNewline` option (#17251) (leaysgur)

## [0.18.0] - 2025-12-15

### 🚀 Features

- afd6c44 oxfmt: Support `quoteProps: consistent` in `Oxfmtrc` (#16721) (leaysgur)
- 28e0682 oxfmt: Enable experimental `package.json` sorting by default (#16593) (leaysgur)

### ⚡ Performance

- 6f3aaba oxfmt: Use `worker_threads` by `tinypool` for prettier formatting (#16618) (leaysgur)

### 📚 Documentation

- 8babdf9 oxfmt: Improve docs for `.oxfmtrc.jsonc` config fields and add markdownDescription fields to JSON Schema (#16587) (connorshea)

## [0.17.0] - 2025-12-08

### 🚀 Features

- 7374856 formatter/sort-imports: Support `options.internalPattern` (#16372) (leaysgur)

## [0.16.0] - 2025-12-01

### 🐛 Bug Fixes

- 9706a1a oxfmt: Ignore unsupported options (#16085) (leaysgur)

## [0.15.0] - 2025-11-24

### 💥 BREAKING CHANGES

- a937890 formatter: [**BREAKING**] Default to `lineWidth: 100` (#15933) (leaysgur)

### 🚀 Features

- 7818e22 formatter/sort-imports: Support `options.groups` (#15831) (leaysgur)

## [0.14.0] - 2025-11-17

### 🚀 Features

- 84de1ca oxlint,oxfmt: Allow comments and also commas for vscode-json-ls (#15612) (leaysgur)

## [0.12.0] - 2025-11-10

### 🚀 Features

- 3251000 oxfmt: Use `prettier` directly and bundle `prettier` (#15544) (Dunqing)
- 5708126 formatter/sort_imports: Add `options.newlinesBetween` (#15369) (leaysgur)

## [0.11.0] - 2025-11-06

### 🐛 Bug Fixes

- 7e0c13e oxfmt: Just run dist/cli.js (#15355) (Yuji Sugiura)


## [0.10.0] - 2025-11-04

### 🚀 Features

- b77f254 oxfmt,formatter: Support `embeddedLanguageFormatting` option (#15216) (leaysgur)

### 🐛 Bug Fixes

- f5d0348 oxfmt: Sync `dependencies` with `npm/oxfmt` and `apps/oxfmt` (#15261) (leaysgur)


## [0.9.0] - 2025-10-30

### 💼 Other

- 6368793 oxfmt: V0.9.0 (#15091) (Boshen)
- aceff66 oxfmt: V0.9.0 (#15088) (Boshen)



## [0.8.0] - 2025-10-22

### 🚀 Features

- 381e08c oxfmt: More friendly JSON schema (#14879) (leaysgur)
- 006708d oxfmt: Support `ignorePatterns` in oxfmtrc (#14875) (leaysgur)



## [0.6.0] - 2025-10-20

### 🚀 Features

- fec2ed9 oxfmt: Use Prettier style config key and value (#14612) (leaysgur)


## [0.5.0] - 2025-10-14

### 🚀 Features

- 8077f9b oxfmt: Provide JSON schema for `.oxfmtrc.json` (#14399) (leaysgur)


## [0.4.0] - 2025-10-09

### 🐛 Bug Fixes

- 59dc17e oxfmt: Change bin script to ESM (#14263) (Boshen)

### 🚜 Refactor

- 226deee oxfmt: Rename build script to `.js` (#14046) (overlookmotel)


## [0.3.0] - 2025-09-19

### 🚀 Features

- b52389a node: Bump `engines` field to require Node.js 20.19.0+ for ESM support (#13879) (Copilot)
- 25437db npm/oxfmt: Convert to ES modules (#13877) (Boshen)

### 📚 Documentation

- 2a35745 oxfmt: The current version does not work; DO NOT USE. (#13844) (Boshen)



