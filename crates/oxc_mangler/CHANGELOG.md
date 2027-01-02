# Changelog

All notable changes to this package will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0).

## [0.165.1] - 2026-12-28

No significant changes.

Full release notes: [0.165.1](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01651---2026-12-28)

## [0.165.0] - 2026-12-28

### ⚡ Performance

- c92dd8a mangler: Generate nested label names on demand (#32462) (Cameron)

Full release notes: [0.165.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01650---2026-12-28)

## [0.164.0] - 2026-12-21

### 🚀 Features

- 6d6bf1d mangler: Reuse short import names to avoid unnecessary aliases (#31400) (Cameron)
- 0ce6280 mangler: Widen two-character binding name groups for large slot counts (#31399) (Cameron)

### ⚡ Performance

- fdc38d2 mangler: Defer slot liveness for wide root scopes (#31522) (Cameron)
- b846646 mangler: Skip slot liveness walks for scopes without nested bindings (#31517) (Cameron)
- b9a4290 mangler: Store slot symbols in a flat buffer (#31516) (Cameron)
- cb48845 mangler: Reduce lookups for reserved and kept names (#31515) (Cameron)
- 898c635 mangler: Skip sorting when all binding names have the same length (#31412) (Cameron)
- 697313a mangler: Process name batches in place (#31411) (Cameron)
- 026014e mangler: Favor reusable slots for sibling parameters in wide scopes (#31366) (Cameron)
- 7060a2f mangler: Allocate slot liveness bitsets only for nonlocal uses (#31322) (Cameron)

Full release notes: [0.164.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01640---2026-12-21)

## [0.163.0] - 2026-12-14

### ⚡ Performance

- b8ede63 mangler: Reuse frequent initials in two-character binding names (#31271) (Cameron)

Full release notes: [0.163.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01630---2026-12-14)

## [0.162.0] - 2026-12-07

### 💥 BREAKING CHANGES

- 3d81e40 ast: [**BREAKING**] Add `Elision` to `ArrayPattern` elements (#30607) (Yuji Sugiura)

### 🐛 Bug Fixes

- d966992 mangler: Keep names of parameters and `catch` bindings with anonymous function defaults (#27732) (baltasarblanco)

Full release notes: [0.162.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01620---2026-12-07)

## [0.161.0] - 2026-11-30

### 🐛 Bug Fixes

- a0c41dd mangler: Keep CommonJS wrapper names on top-level bindings (#27975) (Cestercian)

Full release notes: [0.161.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01610---2026-11-30)

## [0.160.0] - 2026-11-23

### 🐛 Bug Fixes

- adf284e mangler: Use debug names for private members (#30061) (Cameron)
- 41dbc08 mangler: Keep names set by redeclarations with keepNames (#30055) (Dunqing)
- 2f6a11f semantic: Keep catch parameters in the catch clause scope (#29635) (Dunqing)

### ⚡ Performance

- 209f078 mangler: Include digits in trailing character frequency order (#29437) (camc314)

Full release notes: [0.160.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01600---2026-11-23)

## [0.159.0] - 2026-11-16

### 🚀 Features

- eb1833e mangler: Mangle labels (#29614) (camc314)

### 🐛 Bug Fixes

- 1dc0ee9 semantic: Preserve catch and var binding identities (#28739) (Dunqing)

### ⚡ Performance

- 846adbb mangler: Skip a liveness walk that never marks a scope (#29391) (Dunqing)

## [0.158.0] - 2026-11-09

### ⚡ Performance

- cc84126 mangler: Inline candidate checks during slot assignment (#28881) (Dunqing)

### 📚 Documentation

- 7acaa4e mangler: Correct naming strategy and pipeline order (#29073) (camc314)

## [0.154.0] - 2026-10-13

### 📚 Documentation

- add0443 mangler: Clarify node ID renumbering in build (#27448) (camc314)

## [0.149.0] - 2026-09-07

### 💥 BREAKING CHANGES

- 66744f0 parser: [**BREAKING**] Rename `panicked` to `fatal_error` in `ParserReturn` (#26382) (overlookmotel)

### ⚡ Performance

- d2354b4 mangler: Use `Ident` for variable names to keep (#26333) (sapphi-red)

## [0.145.0] - 2026-08-18

### 🚀 Features

- 2f5cdb1 minifier: Add property name mangling (#24740) (Dunqing)
- 4922141 mangler: Deduplicate private accessor names (#25601) (camc314)

### 🐛 Bug Fixes

- 80484ce mangler: Correct base54 safety comment (#25606) (camc314)
- 771d79a mangler: Exclude non-manglable symbols from slot assignment (#25539) (sapphi-red)

### ⚡ Performance

- 757f3d4 mangler: Share allocated names across reused slots (#25605) (camc314)

### 📚 Documentation

- 31e571d mangler: Update code example (#25599) (camc314)

## [0.143.0] - 2026-08-03

### 💥 BREAKING CHANGES

- 1bdedd1 ast: [**BREAKING**] Introduce `ExportDeclaration`, `ExportFromDeclaration` (#25095) (camc314)

## [0.139.0] - 2026-07-06

### 🚀 Features

- 4eb074e mangler: Add `reserved` option for names that must not be mangled (#24041) (Dunqing)

### 🐛 Bug Fixes

- 652fbaf mangler: Keep names of destructured exported bindings (#24036) (Dunqing)

## [0.138.0] - 2026-06-29

### 🐛 Bug Fixes

- 8c07cad all: Enable `disable_old_builder` Cargo feature for `oxc_ast` crate in tests (#23888) (overlookmotel)

## [0.137.0] - 2026-06-18

### ⚡ Performance

- cf24329 mangler: Compile slot sort once instead of per CAPACITY (#23577) (Boshen)
- 3170c0e semantic,mangler,minifier: Fix `Semantic::stats` node count and reuse stats in mangler builds (#23352) (Boshen)

## [0.135.0] - 2026-06-08

### 🚀 Features

- 85efabf semantic: Make building the class table optional, off by default (#22862) (Boshen)

## [0.127.0] - 2026-04-20

### 🐛 Bug Fixes

- 50e9d26 mangler: Assign correct slot to shadowed function-expression names (#21535) (Dunqing)

## [0.125.0] - 2026-04-13

### 💥 BREAKING CHANGES

- 382958a span: [**BREAKING**] Remove re-exports of string types from `oxc_span` crate (#21246) (overlookmotel)

## [0.113.0] - 2026-02-10

### 💥 BREAKING CHANGES

- 2bf7293 mangler: [**BREAKING**] Enable `top_level` by default for modules and commonjs (#18278) (sapphi-red)

### ⚡ Performance

- e7595d1 mangler: Use BitSet for exported symbols set (#19023) (sapphi-red)
- 69a8d85 mangler: Use BitSet for keep_names symbols set (#19028) (sapphi-red)

## [0.111.0] - 2026-01-26

### 💥 BREAKING CHANGES

- 777fc40 ast: [**BREAKING**] Add `Ident` type (#18354) (Boshen)

## [0.110.0] - 2026-01-19

### 🐛 Bug Fixes

- ee9f6a4 mangler: Use `retain` instead of `truncate` to remove empty frequency slots (#18225) (Dunqing)

## [0.109.0] - 2026-01-19

### 🐛 Bug Fixes

- f69b6da mangler: Reserve names from eval-containing scopes (#18037) (camc314)

### ⚡ Performance

- 91c143f mangler: Remove `frequencies` items if they are unused (#18183) (Dunqing)
- 9af52c6 mangler: Turn off `scope_tree_child_ids` for `SemanticBuilder` (#18122) (Dunqing)

## [0.107.0] - 2026-01-05

### 🚀 Features

- 23680a3 mangler: Skip mangling only in scopes affected by direct eval (#17612) (camc314)

## [0.106.0] - 2025-12-29

### ⚡ Performance

- e073925 mangler: Early exit in liveness walk when scope already marked live (#17382) (camc314)
- 50f0ddd mangler: Optimize slot assignment with pre-computed ancestor sets (#17379) (camc314)
- c3ff642 mangler: Avoid `ToString` allocations (#17378) (camc314)


## [0.95.0] - 2025-10-15

### 🚀 Features

- bce31b5 napi/playground: Call `with_private_member_mappings()` for private class member mangling (#14380) (copilot-swe-agent)


## [0.94.0] - 2025-10-06

### 🚀 Features

- 3656908 rust: Oxc-index-vec v4.0 (#14254) (Boshen)

### 🐛 Bug Fixes

- c257b41 mangler: Avoid reusing same mangled names in the outer class (#14362) (sapphi-red)
- fc519c8 mangler: Mangle private class members in subsequent classes correctly (#14361) (sapphi-red)
- 5d3114c mangler: Allow using typescript keywords as variable names (#14315) (sapphi-red)


## [0.93.0] - 2025-09-28

### 🐛 Bug Fixes

- d02d750 mangler: Mangle non top-level `exports` variable (#14169) (sapphi-red)


## [0.92.0] - 2025-09-24

### 🚀 Features

- 0fe4d95 mangler: Mangle private class members (#14027) (sapphi-red)


## [0.91.0] - 2025-09-22

### 💼 Other

- fb347da crates: V0.91.0 (#13961) (Boshen)







## [0.86.0] - 2025-08-31

### 🚀 Features

- afa0877 allocator: Introduce `BitSet` type (#13449) (overlookmotel)

### 🐛 Bug Fixes

- e3f953d mangler: Keep names for parenthesized functions and classes (#13421) (sapphi-red)

### ⚡ Performance

- 0d66399 mangler: Store slot indexes as `u32`s (#13462) (overlookmotel)
- caf40c5 mangler: Do not sort `Vec` if empty (#13461) (overlookmotel)
- e473b83 mangler: Replace `FixedBitSet` with `BitSet` based on Rolldown's implementation (#13419) (sapphi-red)










## [0.80.0] - 2025-08-03

### 🚜 Refactor

- 77d397a mangler: Move `NodeId` lookup into `is_name_set_reference_node` (#12664) (overlookmotel)

### 📚 Documentation

- de1de35 rust: Add comprehensive README.md documentation for all Rust crates (#12706) (Copilot)

### ⚡ Performance

- 4adc1ed mangler: Remove unnecessary `AstNode` lookups (#12663) (overlookmotel)



## [0.79.0] - 2025-07-30

### 🚜 Refactor

- a696227 linter: Remove AstKind for SimpleAssignmentTarget (#12401) (Tyler Earls)





## [0.77.1] - 2025-07-16

### 🚜 Refactor

- ee761de ast: Remove `AstKind` for `AssignmentTarget` (#12252) (Tyler Earls)


## [0.77.0] - 2025-07-12

### ⚡ Performance

- c7889c3 semantic,linter: Simplify implementation and uses of ancestors iterators (#12164) (Ulrich Stark)


## [0.76.0] - 2025-07-08

### 🚜 Refactor

- 54cf5cb semantic: Remove Option from parent_* methods (#12087) (Ulrich Stark)


## [0.75.1] - 2025-07-03

### 🚜 Refactor

- f7a2ae4 ast: Add `AstKind` for `AssignmentTargetPropertyIdentifier`, `AssignmentTargetPropertyProperty` (#11985) (camc314)






## [0.73.0] - 2025-06-13

### 🚜 Refactor

- bfa05f2 mangler: Use bump allocator for internal storage (#11409) (camchenry)
- fa4966d mangler: Use external allocator (#11408) (camchenry)


# Changelog

All notable changes to this package will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/), and this project does not adhere to [Semantic Versioning](https://semver.org/spec/v2.0.0.html) until v1.0.0.

## [0.71.0] - 2025-05-20

- 65a6419 mangler: [**BREAKING**] `Mangler::build_with_semantic` take mut ref to `Semantic` (#11132) (overlookmotel)

### Performance


## [0.61.2] - 2025-03-23

### Features

- ea3de06 mangler: Support `keep_names` option (#9898) (sapphi-red)
- 9992559 mangler: Collect symbols that is used to set `name` property (#9897) (sapphi-red)

## [0.61.0] - 2025-03-20

### Performance

- b272893 mangler, minifier: Initialize a Vec with a specific value using `Vec::from_iter_in` combined with `repeat_with` (#9908) (Dunqing)

## [0.60.0] - 2025-03-18

- b3ce925 data_structures: [**BREAKING**] Put all parts behind features (#9849) (overlookmotel)

### Features


## [0.58.0] - 2025-03-13

### Documentation

- a6c9b09 napi/minifier: Improve documentation (#9736) (Boshen)

## [0.57.0] - 2025-03-11

- 3c6f140 semantic: [**BREAKING**] Make `Scoping` methods consistent (#9628) (Boshen)

- ef6e0cc semantic: [**BREAKING**] Combine `SymbolTable` and `ScopeTree` into `Scoping` (#9615) (Boshen)

- 7331656 semantic: [**BREAKING**] Rename `SymbolTable` and `ScopeTree` methods (#9613) (Boshen)

- 23738bf semantic: [**BREAKING**] Introduce `Scoping` (#9611) (Boshen)

### Refactor


## [0.55.0] - 2025-03-05

### Features

- 29041fb data_structures: Move `InlineString` into `oxc_data_structures` crate (#9549) (overlookmotel)

### Performance

- bc14ee5 mangler: Use shorter `InlineString` (#9552) (overlookmotel)

## [0.53.0] - 2025-02-26

### Refactor

- c31b53f mangler: Reduce scope of `unsafe` blocks (#9321) (overlookmotel)
- f10a6da mangler: Move base54 into seperate mod (#9278) (Cameron)

## [0.52.0] - 2025-02-21

### Features

- dde05e3 mangler: Opt-out of direct eval (#9191) (Boshen)

### Refactor

- 3f0b5b3 mangler: Use `iter::repeat_n` (#9272) (overlookmotel)

## [0.49.0] - 2025-02-10

### Bug Fixes

- f11dff0 mangler, prettier, ast_tools: Remove methods which are unstable in our MSRV (#8929) (overlookmotel)

## [0.48.2] - 2025-02-02

### Features

- 86b6219 mangler: Use characters in the order of their likely frequency (#8771) (sapphi-red)

### Performance

- 2e4ff91 manger: Revert "perf(manger): remove useless tmp_bindings (#8735)" (#8741) (Dunqing)

### Refactor

- 6aa2dde codegen: Accept SymbolTable instead of Mangler (#8829) (Daniel Bulant)

## [0.48.1] - 2025-01-26

### Features

- 6589c3b mangler: Reuse variable names (#8562) (翠 / green)

### Bug Fixes

- 33de70a mangler: Handle cases where a var is declared in a block scope (#8706) (翠 / green)

### Performance

- dc0b0f2 manger: Remove useless `tmp_bindings` (#8735) (Dunqing)
- e472ced mangler: Optimize handling of collecting lived scope ids (#8724) (Dunqing)

### Refactor

- 52a37d0 mangler: Simplify initialization of `slots` (#8734) (Dunqing)

## [0.48.0] - 2025-01-24

### Refactor

- ac4f98e span: Derive `Copy` on `Atom` (#8596) (branchseer)

## [0.47.0] - 2025-01-18

### Performance

- d17021c mangler: Optimize `base54` function (#8557) (overlookmotel)
- 6b52d7a mangler: Use a single allocation space for temporary vecs (#8495) (Boshen)

## [0.46.0] - 2025-01-14

### Performance

- 7a8200c mangler: Allocate base54 name without heap allocation (#8472) (Boshen)
- 31dac22 mangler: Allocate data in arena (#8471) (Boshen)
- 372eb09 minifier: Preallocate mangler's semantic data (#8451) (Boshen)

## [0.45.0] - 2025-01-11

### Bug Fixes

- 5c63414 mangler: Keep exported symbols for `top_level: true` (#7927) (翠 / green)

## [0.43.0] - 2024-12-21

### Performance

- 414e828 semantic: Allocate symbol data in Allocator (#8012) (Boshen)

### Refactor

- 02f968d semantic: Change `Bindings` to a plain `FxHashMap` (#8019) (Boshen)

## [0.42.0] - 2024-12-18

### Features

- db9e93b mangler: Mangle top level variables (#7907) (翠 / green)

## [0.33.0] - 2024-10-24

### Refactor

- e59b5d9 minifier: Dereference `SymbolId` as soon as possible (#6823) (overlookmotel)

## [0.30.0] - 2024-09-23

### Bug Fixes

- 362c427 mangler,codegen: Do not mangle top level symbols (#5965) (Boshen)

### Performance

- c477424 mangler: Use `sort_unstable_by_key` instead of `sort_by` (#5948) (Boshen)

## [0.28.0] - 2024-09-11

- b060525 semantic: [**BREAKING**] Remove `source_type` argument from `SemanticBuilder::new` (#5553) (Boshen)

### Refactor


## [0.25.0] - 2024-08-23

- 5f4c9ab semantic: [**BREAKING**] Rename `SymbolTable::get_flag` to `get_flags` (#5030) (overlookmotel)

### Refactor

- ca70cc7 linter, mangler, parser, semantic, transformer, traverse, wasm: Rename various `flag` vars to `flags` (#5028) (overlookmotel)
- b4407c4 oxc,mangler: `oxc` crate add mangler; mangler use options API (Boshen)

## [0.22.1] - 2024-07-27

### Performance

- 963a2d1 mangler: Reduce unnecessary allocation (#4498) (Dunqing)

### Refactor

- 7cd53f3 semantic: Var hoisting (#4379) (Dunqing)
- c99b3eb syntax: Give `ScopeId` a niche (#4468) (overlookmotel)

## [0.22.0] - 2024-07-23

### Bug Fixes

- 3d88f20 codegen: Print shorthand for all `{ x }` variants (#4374) (Boshen)

## [0.21.0] - 2024-07-18

### Features

- 5d17675 mangler: Add debug mode (#4314) (Boshen)
- e3e663b mangler: Initialize crate and integrate into minifier (#4197) (Boshen)

### Bug Fixes

- 3df9e69 mangler: No shorthand `BindingProperty`; handle var hoisting and export variables (#4319) (Boshen)

