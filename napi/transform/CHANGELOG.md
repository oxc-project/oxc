# Changelog

All notable changes to this package will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0).

## [0.165.1] - 2026-12-28

### 🐛 Bug Fixes

- 246083a transformer/class-properties: Avoid a panic on parameter decorators in static initializers (#32506) (Cameron)

Full release notes: [0.165.1](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01651---2026-12-28)

## [0.165.0] - 2026-12-28

### 🚀 Features

- 185530c transformer: Warn when legacy ignores decorator.lower (#31940) (Dunqing)

### 🐛 Bug Fixes

- e6c639c transformer/object-rest-spread: Lower object rest nested in array rest bindings (#32406) (Cameron)
- 0686d76 transformer/nullish-coalescing-operator: Preserve direct eval bindings in parameter defaults (#32420) (Cameron)
- f948648 transformer/jsx: Keep expression comments on lowered JSX calls (#32418) (Cameron)
- 533958c transformer/class-properties: Emit private method helpers inside unbraced statements (#32414) (Cameron)
- 78c61d4 transformer/class-properties: Isolate private storage across loop iterations (#32410) (Cameron)
- 69e9a02 transformer/object-rest-spread: Preserve loop head scope when lowering object rest (#32405) (Cameron)
- 134b598 transformer/object-rest-spread: Allow var redeclarations of object rest parameters (#32404) (Cameron)
- a63d508 isolated_declarations: Prevent return count overflow in large functions (#32396) (Cameron)
- 5db7674 transformer/nullish-coalescing-operator: Preserve anonymous function and class names (#32390) (Cameron)
- c96e84d transformer/class-properties: Evaluate substitutions before throwing for non-callable `super` tags (#32374) (Cameron)
- e1eb4e0 isolated_declarations: Leave unary operations on strings unevaluated (#32360) (Cameron)
- 424e97b isolated_declarations: Resolve enum members before numeric globals (#32357) (Cameron)
- a04b1cd transformer/typescript: Hoist block functions in sloppy scripts (#32341) (Cameron)
- 1645481 transformer/typescript: Preserve runtime bindings in merged namespaces (#32340) (Cameron)
- ab4b299 transformer/typescript: Drop stale references from folded enum initializers (#32338) (Cameron)
- 3b5e4c4 transformer/typescript: Declare enums after erased namespaces (#32337) (Cameron)
- 2ab76a1 transformer/typescript: Erase type-only export assignments (#32336) (Cameron)
- 55df7fc transformer/typescript: Erase aliases to type-only namespaces (#32332) (Cameron)
- c947a2e codegen: Align leading asterisks in multiline block comments (#32327) (Cameron)
- 49a46ec transformer/typescript: Bind enum self-references to the generated parameter (#32325) (Cameron)
- 6297c10 transformer/typescript: Drop references from erased declaration files (#32321) (Cameron)
- b2c6879 transformer: Initialize enum bindings before evaluating members (#32319) (Cameron)
- 6583a13 transformer: Preserve the receiver of super tagged templates (#32303) (Cameron)
- cc17f55 transformer: Defer read-only private destructuring errors until assignment (#32309) (Cameron)
- d349f48 transformer: Initialize namespace exports before subsequent declarators (#32314) (Cameron)
- 9d0b1a3 transformer: Preserve optional chain receivers in tagged templates (#32312) (Cameron)
- e0a3d9b transformer: Capture mutable receivers before calling private getters (#32306) (Cameron)
- cbaede9 transformer: Isolate private logical assignment receivers in parameter patterns (#32302) (Cameron)
- e98a274 transformer: Preserve computed super keys across logical assignments (#32300) (Cameron)
- 7f8f9da transformer/decorators: Preserve runtime references in legacy decorator metadata (#32064) (Cameron)
- b162082 transformer: Fix references to cloned, removed and renamed code (#31994) (Dunqing)
- cfc8014 transformer: Keep the direct `eval` scope flag in sync when moving code (#31993) (Dunqing)
- 28f6ed4 transformer: Bind generated declarations in the scope they are printed in (#31992) (Dunqing)
- 34eff11 transformer/typescript: Drop references from erased declarations and class members (#32050) (Cameron)
- 6b6c2d1 semantic: Preserve runtime bindings when erasing TypeScript declarations (#32047) (Cameron)
- 278b7b5 transformer/typescript: Remove stale bindings for erased embedded enums (#32037) (Cameron)
- 81beffe transformer/class-properties: Correct scopes for class temporaries and private method helpers (#32035) (Cameron)
- 81774ef transformer/object-rest-spread: Preserve parameter default references (#32033) (Cameron)
- 6e413c7 transformer/explicit-resource-management: Skip ambient declarations when lowering top-level `using` (#32029) (Cameron)
- b101e64 transformer/nullish-coalescing-operator: Correct temporary scopes in parameter patterns (#32027) (Cameron)
- 0148c7e transformer/class-properties: Preserve destructuring keys when renaming constructor bindings (#32013) (Cameron)
- b159d3d transformer/class-properties: Preserve member references in parenthesized private field chains (#32008) (Cameron)
- 0ea39a5 transformer/class-properties: Preserve receivers for parenthesized private tags (#32006) (Cameron)

### ⚡ Performance

- c82b0e6 isolated_declarations: Find the last required parameter once (#32400) (Cameron)
- 4a44727 transformer/typescript: Keep enum inlining out of the expression walker (#32328) (Cameron)

Full release notes: [0.165.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01650---2026-12-28)

## [0.164.0] - 2026-12-21

### 💥 BREAKING CHANGES

- d2991ec transformer/decorators: [**BREAKING**] Lower decorators by default when a target is set (4/4) (#28882) (Dunqing)
- 1ef5475 transformer/decorators: [**BREAKING**] Handle class decorators that replace the class (3/4) (#29751) (Dunqing)
- 1316daf ast,traverse,transformer,minifier: [**BREAKING**] Allocate `NodeIds` in `AstBuilder` (#31024) (Cameron)

### 🚀 Features

- ebec927 transformer/decorators: Lower `@dec` on class members and classes (2/4) (#29750) (Dunqing)
- 6378a9e transformer/decorators: Lower `accessor` fields without decorators (#29749) (Dunqing)
- cd10206 ast: Add `DummyAstBuilder` and migrate detached call sites (#31023) (Cameron)

### 🐛 Bug Fixes

- 8d992cb codegen: Preserve comments using node IDs (#31578) (Cameron)
- 14a70e6 transformer/object-rest-spread: Preserve `__proto__` after a spread (#31733) (Cameron)
- 1cd09d8 transformer/optional-chaining: Isolate temporaries in parameter defaults (#23641) (Jerry Zhao)
- 5e0ed6d transformer/module_runner: Preserve unbound calls through wrappers (#28143) (Max Schwenk)
- 2f1d600 transformer/typescript: Keep decorated field key IDs on emitted assignments (#31646) (Cameron)
- 4eb3753 codegen: Cover generated lines which no mapping reaches (#31388) (Dunqing)

### ⚡ Performance

- 9db4b16 transformer/class-properties: Skip initializer scans when names cannot clash (#31669) (Cameron)
- 40509cf transformer/jsx: Reuse attribute literals and avoid single-child arrays (#31667) (Cameron)
- a671901 transformer/react-refresh: Skip function bodies without candidate references (#31666) (Cameron)
- 60ccea3 transformer/react-refresh: Skip call exits without a pending signature (#31665) (Cameron)
- 8c94f44 transformer/jsx: Trim JSX text at line boundaries (#31664) (Cameron)
- f1a7f1d transformer: Skip expression entry hooks for unaffected nodes (#31641) (Cameron)
- 2f36fd2 transformer/react-refresh: Skip JSX binding collection without candidates (#31640) (Cameron)
- 2b19236 transformer: Skip statement hooks for unaffected statement kinds (#31630) (Cameron)
- 041ec22 transformer/react-jsx-source: Count JSX line breaks with sparse checkpoints (#31628) (Cameron)
- 137146c isolated_declarations: Limit expando checks to names with property assignments (#31633) (Cameron)
- 28e3f09 transformer/react-jsx-source: Index JSX source positions on demand (#31627) (Cameron)
- ebcc072 transformer/styled-components: Skip hooks when no bindings are imported (#31626) (Cameron)

### 📚 Documentation

- 31bc807 agents: Scope compiler testing guidance to the owning crates (#31781) (Cameron)

Full release notes: [0.164.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01640---2026-12-21)

## [0.163.0] - 2026-12-14

### 🐛 Bug Fixes

- 4d45707 transformer/optional-chaining: Preserve the receiver across reassignment (#31338) (Cameron)
- 38ace54 transformer/react-jsx-source: Use ECMAScript line breaks for JSX locations (#31228) (Cameron)
- 15eae4b transformer/object-rest-spread: Keep `var` in for loop heads (#29313) (Ashok Ram)
- 100302f transformer/legacy-decorator: Pass key of decorated fields lowered by target (#30958) (oxc-captain[bot])

Full release notes: [0.163.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01630---2026-12-14)

## [0.162.0] - 2026-12-07

### 💥 BREAKING CHANGES

- 614fe8f compat: [**BREAKING**] Precompute feature bitmasks on `EngineTargets` (#30683) (Cameron)
- 3d81e40 ast: [**BREAKING**] Add `Elision` to `ArrayPattern` elements (#30607) (Yuji Sugiura)
- 5b041eb ast: [**BREAKING**] Add `Elision` to `ArrayAssignmentTarget` elements (#30606) (Yuji Sugiura)

### 🚀 Features

- ee6af97 parser: Support attributes on ambient modules (#26247) (Cameron)
- b872ffa napi: Expose structured diagnostic codes (#30564) (Boshen)

### 🐛 Bug Fixes

- e6a7eab transformer/legacy-decorator: Emit `BigInt` metadata for negative bigint literal types (#30329) (oxc-captain[bot])
- c3463a7 codegen: Don't split call arguments for a comment inside the last argument (#30557) (Dunqing)
- eb4b880 transformer_plugins: Do not add references when a define cannot replace an assignment target (#30765) (Jerry Zhao)

Full release notes: [0.162.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01620---2026-12-07)

## [0.161.0] - 2026-11-30

### 💥 BREAKING CHANGES

- b7dd935 ast: [**BREAKING**] Split object methods into `ObjectMethodProperty` (#29951) (Cameron)

### 🚀 Features

- 746ad93 transformer: Expose `Helper::ALL` and check `@oxc-project/runtime` ships every helper (#30250) (Dunqing)
- 697a09b transformer: Expose whether env options lower any JavaScript syntax (#30251) (Dunqing)

### 🐛 Bug Fixes

- 0f7b19f transformer/class-properties: Map private name storage declarations to their source (#30552) (Dunqing)
- 4b63792 napi: Type source map `sources` as `Array<string | null>` (#30344) (Cameron)
- ab59476 transformer: Map lowered auto-accessors and class field initializers to their source (#30326) (Dunqing)
- 56b8f4f transformer/legacy-decorator: Evaluate computed keys of decorated `declare` fields (#30264) (Dunqing)
- f10f033 napi/transform: Correct error messages for compile options (#30280) (overlookmotel)
- 5a0133f transformer/typescript: Don't evaluate keys of `declare` fields with `removeClassFieldsWithoutInitializer` (#30272) (Dunqing)
- 983509d transformer/object-rest-spread: Reparent scopes of destructuring moved into the loop body (#30220) (Dunqing)
- f7ec42a transformer/class-properties: Reparent scopes of computed keys moved out of the class (#30218) (Dunqing)
- a876984 transformer/async-generator-functions: Reparent scopes of the for-await iterable (#30216) (Dunqing)
- 30f2001 transformer/legacy-decorator: Keep class decorators when a member decorator uses private-in (#30215) (Dunqing)
- 6fe9062 transformer/legacy-decorator: Reparent scopes of decorator expressions moved out of the class (#30214) (Dunqing)
- 1abb96d transformer/typescript: Hide computed key methods from decorators (#30184) (Dunqing)
- 9353d2c transformer/typescript: Preserve computed key context (#30148) (Dunqing)
- f2f83f8 transformer/legacy-decorator: Keep decorated static fields with `setPublicClassFields` (#29979) (Dunqing)

### ⚡ Performance

- d3e39c5 napi: Drop all data on worker thread (#30434) (overlookmotel)

### 📚 Documentation

- e18e0b3 napi: Improve JSDoc comments for all NAPI entry point functions (#30437) (overlookmotel)

Full release notes: [0.161.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01610---2026-11-30)

## [0.160.0] - 2026-11-23

### 💥 BREAKING CHANGES

- b90b3aa ast: [**BREAKING**] Remove `base` field from `NumericLiteral` and `BigIntLiteral` (#29919) (overlookmotel)

### 🐛 Bug Fixes

- 38cd470 transformer: Share auto-accessor lowering and fix its private storage names (#29449) (Dunqing)
- 4b1efd3 transformer/legacy-decorator: Move class self-references to alias symbol (#30056) (Dunqing)
- bbe2fba transformer/legacy-decorator: Avoid class name shadowing in static setters (#30058) (Dunqing)
- 8921865 transformer/legacy-decorator: Keep static private brand checks on the original class (#30054) (Dunqing)
- abb3593 transformer/legacy-decorator: Share anonymous default class bindings (#29753) (Dunqing)
- 52b5506 transformer/class-properties: Preserve names of anonymous classes (#29931) (Dunqing)
- 08023ad transformer: Keep TypeScript assign semantics for preserved classes (#29930) (Dunqing)
- 831fbca transformer: Don't fold computed key assignments into non-computed method keys (#29912) (Dunqing)
- 6db561f transformer: Keep correct keys on leftover fields with setPublicClassFields (#29911) (Dunqing)
- bdbed9e transformer/async-to-generator: Avoid invalid and shadowing inferred function names (#29815) (YT)
- 1aadbe7 isolated-declarations: Preserve const literal initializers through parentheses (#29041) (camc314)
- a7ea78b transformer: Keep classes whose decorators are preserved (#29748) (Dunqing)
- 5ece804 transformer/async-to-generator: Remove leading digits from inferred function names (#29816) (YT)
- 2f6a11f semantic: Keep catch parameters in the catch clause scope (#29635) (Dunqing)
- d59aa8e transformer/legacy-decorator: Apply static member decorators last (#27744) (Yunus Ozen)
- 97307e3 transformer/legacy-decorator: Emit `String`/`Number` metadata for enums declared after the class (#29724) (Max Schwenk)
- 3586c66 transformer: Preserve object rest assignment evaluation (#29645) (Boshen)
- f22757c transformer/class-properties: Preserve receivers in TS-wrapped private calls (#29684) (camc314)
- 0e1ef65 transformer/exponentiation-operator: Scope default parameter temporaries (#29685) (camc314)

### ⚡ Performance

- 892f086 various: Avoid copying source text in `OxcDiagnostic::render_with_source_code` callers (#29850) (overlookmotel)

### 📚 Documentation

- 3ff249b skills: Share PR title guidance with triagebot (#29980) (Cameron)
- 1da6ea8 skills: Merge PR guidance into pr-guide skill (#29866) (Dunqing)

Full release notes: [0.160.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01600---2026-11-23)

## [0.159.0] - 2026-11-16

### 🐛 Bug Fixes

- 19b1691 isolated-declarations: Retain types used by exported ambient variables (#28996) (camc314)

## [0.158.0] - 2026-11-09

### 🐛 Bug Fixes

- 67ac6be isolated-declarations: Evaluate enum template literal initializers (#28997) (camc314)

## [0.152.0] - 2026-09-28

### 🚀 Features

- f585cb4 napi: Add threadless WASI builds (#26898) (Boshen)

## [0.145.0] - 2026-08-18

### 🐛 Bug Fixes

- db44651 napi: Disable reuseWorker in browser bindings (#25640) (leaysgur)

## [0.136.0] - 2026-06-15

### 💥 BREAKING CHANGES

- 7a24911 codegen: [**BREAKING**] Borrow sourcemaps from codegen (#23422) (Boshen)
- bb0ed44 transformer: [**BREAKING**] Disable styled-components transpileTemplateLiterals by default (#23171) (Boshen)

### 🚀 Features

- ec266bb transformer: Run React Compiler as a feature-gated transform pass (#23201) (Boshen)

## [0.135.0] - 2026-06-08

### 🚀 Features

- b846ab2 react_compiler: Integrate the Rust port of the React Compiler (#22942) (Boshen)

## [0.133.0] - 2026-05-26

### 🚀 Features

- ee659b6 transformer/legacy-decorator: Add `strictNullChecks` option for nullable-union design:type (#22266) (Kyle Cannon)

## [0.128.0] - 2026-04-27

### 📚 Documentation

- e4cea25 transform: Use the `node:` namespace in the example (#19998) (루밀LuMir)

### 🛡️ Security

- d8076c9 deps: Update rolldown (#21639) (renovate)

## [0.126.0] - 2026-04-15

### 🚀 Features

- f5deb55 napi/transform: Expose `optimizeConstEnums` and `optimizeEnums` options (#21388) (Dunqing)

## [0.125.0] - 2026-04-13

### 🚀 Features

- e7e1aea transformer/typescript: Add `optimize_enums` option for regular enum inlining (#20539) (Dunqing)

## [0.117.0] - 2026-03-09

### 🐛 Bug Fixes

- ee0491e apps,napi: Explicitly specify libs in tsconfigs (#20071) (camc314)

### ⚡ Performance

- 2baa5fb napi: Unify build-test profile to coverage for cache sharing (#20090) (Boshen)

## [0.113.0] - 2026-02-10

### 🐛 Bug Fixes

- 487601b napi: Disable mimalloc on Windows to fix worker_threads crash (#18923) (Boshen)

## [0.112.0] - 2026-02-02

### 📚 Documentation

- 3d01fa1 transformer: Update links to use Oxc docs (#18722) (sapphi-red)

## [0.111.0] - 2026-01-26

### 📚 Documentation

- 8ccd853 npm: Update package homepage URLs and add keywords (#18509) (Boshen)

## [0.109.0] - 2026-01-19

### 🚀 Features

- 6e8fa80 napi/parser, napi/transform: Accept `sourceType: "commonjs"` (#18197) (overlookmotel)
- 66b8c02 parser: Implement unambiguous module parsing for JS/TS files (#18124) (Boshen)

## [0.102.0] - 2025-12-08

### 💥 BREAKING CHANGES

- 083fea9 napi/parser: [**BREAKING**] Represent empty optional fields on JS side as `null` (#16411) (overlookmotel)

## [0.100.0] - 2025-12-01

### 💥 BREAKING CHANGES

- 934d873 napi: [**BREAKING**] Drop `armv7-unknown-linux-musleabihf` support (#16105) (Boshen)

## [0.98.0] - 2025-11-17

### 💥 BREAKING CHANGES

- ea51b0b napi: [**BREAKING**] Standardize function naming with sync suffixes (#15661) (Boshen)

## [0.97.0] - 2025-11-11

### 📚 Documentation

- 4b904b1 transformer: Clarify `jsx.pure` option would affect JSX elements (#15376) (sapphi-red)



## [0.94.0] - 2025-10-06

### 🚀 Features

- 588acd5 transformer: Add ES2026 target for explicit resource management (#14330) (Boshen)

### 🐛 Bug Fixes

- 013e053 napi/transform: Fix define plugin not applying DCE correctly (#14264) (Boshen)


## [0.94.0] - 2025-10-06

### 🚀 Features

- 588acd5 transformer: Add ES2026 target for explicit resource management (#14330) (Boshen)

### 🐛 Bug Fixes

- 013e053 napi/transform: Fix define plugin not applying DCE correctly (#14264) (Boshen)




## [0.92.0] - 2025-09-24

### 🐛 Bug Fixes

- 2f9e16d napi/minifier, napi/transformer: Rename CommonJS file to `.cjs` (#14047) (overlookmotel)

### 🚜 Refactor

- cc0019f napi: Move scripts into `scripts` directory (#14048) (overlookmotel)


## [0.92.0] - 2025-09-24

### 🐛 Bug Fixes

- 2f9e16d napi/minifier, napi/transformer: Rename CommonJS file to `.cjs` (#14047) (overlookmotel)

### 🚜 Refactor

- cc0019f napi: Move scripts into `scripts` directory (#14048) (overlookmotel)


## [0.91.0] - 2025-09-22

### 🐛 Bug Fixes

- 21bbf95 napi: Rebuild bindings file for NAPI packages (#13889) (overlookmotel)

### 📚 Documentation

- 7a50ad9 napi/parser, napi/transform: Correct README examples (#13934) (overlookmotel)

### 💼 Other

- fb347da crates: V0.91.0 (#13961) (Boshen)


## [0.91.0] - 2025-09-22

### 🐛 Bug Fixes

- 21bbf95 napi: Rebuild bindings file for NAPI packages (#13889) (overlookmotel)

### 📚 Documentation

- 7a50ad9 napi/parser, napi/transform: Correct README examples (#13934) (overlookmotel)

### 💼 Other

- fb347da crates: V0.91.0 (#13961) (Boshen)


## [0.91.0] - 2025-09-21

### 🐛 Bug Fixes

- 21bbf95 napi: Rebuild bindings file for NAPI packages (#13889) (overlookmotel)

### 📚 Documentation

- 7a50ad9 napi/parser, napi/transform: Correct README examples (#13934) (overlookmotel)


## [0.91.0] - 2025-09-21

### 🐛 Bug Fixes

- 21bbf95 napi: Rebuild bindings file for NAPI packages (#13889) (overlookmotel)

### 📚 Documentation

- 7a50ad9 napi/parser, napi/transform: Correct README examples (#13934) (overlookmotel)


## [0.90.0] - 2025-09-18

### 🚀 Features

- 70c402b napi/transform: Add async transform function (#13881) (Boshen)
- b52389a node: Bump `engines` field to require Node.js 20.19.0+ for ESM support (#13879) (Copilot)

### 🐛 Bug Fixes

- 9796ec1 napi: Fix binding files (Boshen)


## [0.90.0] - 2025-09-18

### 🚀 Features

- 70c402b napi/transform: Add async transform function (#13881) (Boshen)
- b52389a node: Bump `engines` field to require Node.js 20.19.0+ for ESM support (#13879) (Copilot)

### 🐛 Bug Fixes

- 9796ec1 napi: Fix binding files (Boshen)














## [0.83.0] - 2025-08-29

### 💥 BREAKING CHANGES

- 34d0a01 napi/minify,transform: [**BREAKING**] Change module type to ESM (#13349) (Boshen)


## [0.83.0] - 2025-08-29

### 💥 BREAKING CHANGES

- 34d0a01 napi/minify,transform: [**BREAKING**] Change module type to ESM (#13349) (Boshen)


## [0.82.3] - 2025-08-20

### 🐛 Bug Fixes

- 76a9865 transformer/legacy-decorator: Metadata should be inserted after all params decorators (#13215) (Dunqing)
- f10ac33 codegen: Remove end sourcemaps for `}`, `]`, `)` (#13180) (Boshen)


## [0.82.3] - 2025-08-20

### 🐛 Bug Fixes

- 76a9865 transformer/legacy-decorator: Metadata should be inserted after all params decorators (#13215) (Dunqing)
- f10ac33 codegen: Remove end sourcemaps for `}`, `]`, `)` (#13180) (Boshen)










## [0.80.0] - 2025-08-03

### 🧪 Testing

- 0ec214b napi: Compile tests in debug mode (#12750) (overlookmotel)


## [0.80.0] - 2025-08-03

### 🧪 Testing

- 0ec214b napi: Compile tests in debug mode (#12750) (overlookmotel)






## [0.78.0] - 2025-07-24

### 💥 BREAKING CHANGES

- ccbcf3e transformer, minifier, syntax: [**BREAKING**] Remove `ESTarget::ES5` (#12448) (Dunqing)

### 🐛 Bug Fixes

- 986c48e transformer/decorator: Transformed decorators should be injected after class-properties has run (#12418) (Dunqing)


## [0.78.0] - 2025-07-24

### 💥 BREAKING CHANGES

- ccbcf3e transformer, minifier, syntax: [**BREAKING**] Remove `ESTarget::ES5` (#12448) (Dunqing)

### 🐛 Bug Fixes

- 986c48e transformer/decorator: Transformed decorators should be injected after class-properties has run (#12418) (Dunqing)


## [0.77.3] - 2025-07-20

### ⚡ Performance

- 8bae417 codegen: Remove the useless tokens generated by some expressions (#12394) (Boshen)


## [0.77.3] - 2025-07-20

### ⚡ Performance

- 8bae417 codegen: Remove the useless tokens generated by some expressions (#12394) (Boshen)






## [0.77.0] - 2025-07-12

### 🚀 Features

- 75ee3a1 napi/transform: Support enabling `StyledComponent` plugin (#12155) (Dunqing)
- 19b97c0 transformer: Support styled components plugin (#12066) (Dunqing)
- 407429a napi/parser,napi/transform: Accept `lang=dts` (#12154) (Boshen)

### 🐛 Bug Fixes

- bfd47f8 transformer/styled-components: Should use source path to generate file hash when the path is absoulte path (#12199) (Dunqing)

### 🚜 Refactor

- baa3726 tests/napi: Add `build-test` script for tests (#12132) (camc314)


## [0.77.0] - 2025-07-12

### 🚀 Features

- 75ee3a1 napi/transform: Support enabling `StyledComponent` plugin (#12155) (Dunqing)
- 19b97c0 transformer: Support styled components plugin (#12066) (Dunqing)
- 407429a napi/parser,napi/transform: Accept `lang=dts` (#12154) (Boshen)

### 🐛 Bug Fixes

- bfd47f8 transformer/styled-components: Should use source path to generate file hash when the path is absoulte path (#12199) (Dunqing)

### 🚜 Refactor

- baa3726 tests/napi: Add `build-test` script for tests (#12132) (camc314)


## [0.76.0] - 2025-07-08

### 💥 BREAKING CHANGES

- 8b30a5b codegen: [**BREAKING**] Introduce `CommentOptions` (#12114) (Boshen)


## [0.76.0] - 2025-07-08

### 💥 BREAKING CHANGES

- 8b30a5b codegen: [**BREAKING**] Introduce `CommentOptions` (#12114) (Boshen)










## [0.73.1] - 2025-06-17

### 🚀 Features

- 81ef443 napi: Add `aarch64-linux-android` target (#11769) (LongYinan)


## [0.73.1] - 2025-06-17

### 🚀 Features

- 81ef443 napi: Add `aarch64-linux-android` target (#11769) (LongYinan)


## [0.73.0] - 2025-06-13

### 📚 Documentation

- b5a6a6e napi: Add stackblitz examples (Boshen)


## [0.73.0] - 2025-06-13

### 📚 Documentation

- b5a6a6e napi: Add stackblitz examples (Boshen)


# Changelog

All notable changes to this package will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/), and this project does not adhere to [Semantic Versioning](https://semver.org/spec/v2.0.0.html) until v1.0.0.

## [0.72.3] - 2025-06-06

### Features

- 1401839 napi: Add webcontainer fallback to transform and minify packages (#11471) (Boshen)

### Bug Fixes

- ab0dd29 napi: Napi build cache problem (#11479) (LongYinan)

## [0.72.3] - 2025-06-06

### Features

- 1401839 napi: Add webcontainer fallback to transform and minify packages (#11471) (Boshen)

### Bug Fixes

- ab0dd29 napi: Napi build cache problem (#11479) (LongYinan)

## [0.71.0] - 2025-05-20

### Features

- d67c9e5 napi: Bump napi to beta (#11159) (Boshen)

### Bug Fixes

- 963167d napi: Fix cfg feature on global_allocator (Boshen)

## [0.71.0] - 2025-05-20

### Features

- d67c9e5 napi: Bump napi to beta (#11159) (Boshen)

### Bug Fixes

- 963167d napi: Fix cfg feature on global_allocator (Boshen)

## [0.70.0] - 2025-05-15

### Features

- 647b6f3 napi: Add arm musl (#10958) (Bernd Storath)

### Bug Fixes

- 635aa96 napi: Computed final source type from `lang` then `sourceType` (#11060) (Boshen)
- 584d8b9 napi: Enable mimalloc `no_opt_arch` feature on linux aarch64 (#11053) (Boshen)

## [0.70.0] - 2025-05-15

### Features

- 647b6f3 napi: Add arm musl (#10958) (Bernd Storath)

### Bug Fixes

- 635aa96 napi: Computed final source type from `lang` then `sourceType` (#11060) (Boshen)
- 584d8b9 napi: Enable mimalloc `no_opt_arch` feature on linux aarch64 (#11053) (Boshen)

## [0.69.0] - 2025-05-09

### Features

- 22ba60b napi: Add `s390x-unknown-linux-gnu` build (#10892) (Boshen)
- 308fe73 napi: Add `x86_64-unknown-freebsd` and `riscv64gc-unknown-linux-gnu` builds (#10886) (Boshen)
- 6de0bc2 transformer/typescript: Support transforming class fields into this assignment (#10854) (Dunqing)

## [0.69.0] - 2025-05-09

### Features

- 22ba60b napi: Add `s390x-unknown-linux-gnu` build (#10892) (Boshen)
- 308fe73 napi: Add `x86_64-unknown-freebsd` and `riscv64gc-unknown-linux-gnu` builds (#10886) (Boshen)
- 6de0bc2 transformer/typescript: Support transforming class fields into this assignment (#10854) (Dunqing)

## [0.68.0] - 2025-05-03

- 315143a codegen: [**BREAKING**] Remove useless `CodeGenerator` type alias (#10702) (Boshen)

### Bug Fixes

- 4795059 transformer_plugins: Provide reference data when identifiers are replaced (#10620) (Boshen)

### Performance

- 88249f7 napi/transform: Do not create temp `String` (#10752) (overlookmotel)

### Refactor


## [0.68.0] - 2025-05-03

- 315143a codegen: [**BREAKING**] Remove useless `CodeGenerator` type alias (#10702) (Boshen)

### Bug Fixes

- 4795059 transformer_plugins: Provide reference data when identifiers are replaced (#10620) (Boshen)

### Performance

- 88249f7 napi/transform: Do not create temp `String` (#10752) (overlookmotel)

### Refactor


## [0.67.0] - 2025-04-27

### Features

- b8414db napi/transform: Support enabling `removeClassFieldsWithoutInitializer` (#10581) (Dunqing)
- 42ca96a transformer, napi/transform: Deprecate `allowDeclareFields` option (#10584) (Dunqing)
- 6bff64e transformer/typescript: Support `removeClassFieldsWithoutInitializer` option (#10576) (Dunqing)
- 1962bc6 transformer_plugins: Split out `oxc_transformer_plugins` crate (#10617) (Boshen)

### Documentation

- 73cd730 transformer: Add documentation for `CompilerAssumptions::set_public_class_fields` (#10582) (Dunqing)

## [0.67.0] - 2025-04-27

### Features

- b8414db napi/transform: Support enabling `removeClassFieldsWithoutInitializer` (#10581) (Dunqing)
- 42ca96a transformer, napi/transform: Deprecate `allowDeclareFields` option (#10584) (Dunqing)
- 6bff64e transformer/typescript: Support `removeClassFieldsWithoutInitializer` option (#10576) (Dunqing)
- 1962bc6 transformer_plugins: Split out `oxc_transformer_plugins` crate (#10617) (Boshen)

### Documentation

- 73cd730 transformer: Add documentation for `CompilerAssumptions::set_public_class_fields` (#10582) (Dunqing)

## [0.65.0] - 2025-04-21

### Documentation

- 78cdb1c transform: Correct tsc's `--isolatedDeclarations` flag (#10502) (ocavue)

## [0.65.0] - 2025-04-21

### Documentation

- 78cdb1c transform: Correct tsc's `--isolatedDeclarations` flag (#10502) (ocavue)

## [0.64.0] - 2025-04-17

### Features

- dfef8b5 transformer: Enable `using` by default (#10333) (Boshen)

### Bug Fixes

- 1ff75bc transformer/module_runner: Hoist export (#10347) (hi-ogawa)

## [0.64.0] - 2025-04-17

### Features

- dfef8b5 transformer: Enable `using` by default (#10333) (Boshen)

### Bug Fixes

- 1ff75bc transformer/module_runner: Hoist export (#10347) (hi-ogawa)

## [0.63.0] - 2025-04-08

### Features

- 78f1b3a transformer: Enable `using` by default (#10286) (Boshen)

## [0.63.0] - 2025-04-08

### Features

- 78f1b3a transformer: Enable `using` by default (#10286) (Boshen)

## [0.61.0] - 2025-03-20

### Features

- 6565fc4 napi: Feature gate allocator (#9921) (Boshen)
- 2cedfe4 napi: Add codeframe to napi error (#9893) (Boshen)

### Refactor

- 961b95d napi: Move common code to `oxc_napi` (#9875) (Boshen)

### Testing

- e637e2e napi/parser: Tweak vitest config (#9878) (Hiroshi Ogawa)

## [0.61.0] - 2025-03-20

### Features

- 6565fc4 napi: Feature gate allocator (#9921) (Boshen)
- 2cedfe4 napi: Add codeframe to napi error (#9893) (Boshen)

### Refactor

- 961b95d napi: Move common code to `oxc_napi` (#9875) (Boshen)

### Testing

- e637e2e napi/parser: Tweak vitest config (#9878) (Hiroshi Ogawa)

## [0.60.0] - 2025-03-18

### Features

- aa3dff8 napi: Add mimalloc to parser and transformr (#9859) (Boshen)

### Refactor

- 7106e5d napi: Disable unused browser fs (#9848) (hi-ogawa)

## [0.60.0] - 2025-03-18

### Features

- aa3dff8 napi: Add mimalloc to parser and transformr (#9859) (Boshen)

### Refactor

- 7106e5d napi: Disable unused browser fs (#9848) (hi-ogawa)

## [0.58.1] - 2025-03-13

### Features

- a8331f7 transformer: Turn off explicit resource management by default (#9749) (Boshen)

## [0.58.1] - 2025-03-13

### Features

- a8331f7 transformer: Turn off explicit resource management by default (#9749) (Boshen)

## [0.58.0] - 2025-03-13

### Features

- 3429898 transformer/module_runner_transform: Remove duplicate `deps` and `dynamicDeps` (#9709) (Dunqing)

## [0.58.0] - 2025-03-13

### Features

- 3429898 transformer/module_runner_transform: Remove duplicate `deps` and `dynamicDeps` (#9709) (Dunqing)

## [0.57.0] - 2025-03-11

- 23738bf semantic: [**BREAKING**] Introduce `Scoping` (#9611) (Boshen)

### Refactor

- c6edafe napi: Remove `npm/oxc-*/` npm packages (#9631) (Boshen)

## [0.57.0] - 2025-03-11

- 23738bf semantic: [**BREAKING**] Introduce `Scoping` (#9611) (Boshen)

### Refactor

- c6edafe napi: Remove `npm/oxc-*/` npm packages (#9631) (Boshen)

## [0.56.4] - 2025-03-07

### Bug Fixes

- c08b7fc napi: Commit wasi files (Boshen)

## [0.55.0] - 2025-03-05

### Features

- 45ace44 transformer: Add `/* @_PURE__ */` annotation for pure calls (#9424) (Dunqing)
- ffd485c transformer, napi/transform: Expose `moduleRunnerTransform` function (#9532) (Dunqing)

## [0.54.0] - 2025-03-04

### Bug Fixes

- b4f050c transformer/legacy-decorator: Metadata incorrectly wrapped by decorateParam (#9490) (Dunqing)

### Testing

- d129055 napi: Add tests for worker threads (#9408) (Boshen)

## [0.52.0] - 2025-02-21

### Features

- 8a5051e napi/transform: Support enabling `emitDecoratorMetadata` (#9190) (Dunqing)
- 90ba283 transformer/decorator: Support emitting decorator metadata (#9057) (Dunqing)

## [0.51.0] - 2025-02-15

### Features

- fef82ff transformer/helper-loader: Replace `@babel/runtime` with `@oxc-project/runtime` (#9059) (Dunqing)

## [0.49.0] - 2025-02-10

### Features

- d6daa75 napi/transform: Support for enabling legacy decorator (#8927) (Dunqing)
- f2d28f3 transformer: Support for transforming legacy decorator (#8614) (Dunqing)

### Styling

- a4a8e7d all: Replace `#[allow]` with `#[expect]` (#8930) (overlookmotel)

## [0.46.0] - 2025-01-14

### Features

- 4ad695d napi/minify: Implement napi (#8478) (Boshen)

## [0.45.0] - 2025-01-11

### Bug Fixes

- 9a03bd2 transformer/typescript: Remove type-only `import =` when `only_remove_type_imports` is true (#8275) (Dunqing)

## [0.42.0] - 2024-12-18

### Features

- c16a851 napi/transform: Add `jsx: 'preserve'` option (#7965) (Boshen)

### Refactor

- 3858221 global: Sort imports (#7883) (overlookmotel)

### Styling

- 7fb9d47 rust: `cargo +nightly fmt` (#7877) (Boshen)

## [0.40.1] - 2024-12-10

### Bug Fixes

- 18d0ce3 napi: Rename `Error` to `OxcError` to avoid name collision (#7780) (Boshen)

## [0.40.0] - 2024-12-10

### Features

- 2803aec napi/transform: Return helpers information (#7737) (Boshen)
- 85eec3c napi/transform,napi/parser: Return structured error object (#7724) (Boshen)
- c98457d napi/transformer: Add runtime helper mode (#7727) (Boshen)

### Bug Fixes

- 245d7d9 oxc_transformer: Alias `es2015` to `es6` (#7673) (Kevin Deng 三咲智子)

### Testing

- c254a5b napi/transform: Use the `expect` API instead of `assert` (#7739) (Boshen)

## [0.39.0] - 2024-12-04

### Features

- 5864352 napi/transform: Add `TransformerOptions::assumptions` (#7601) (翠 / green)
- 771c698 oxc: Remove `oxc_napi` crate (#7634) (Boshen)
- bd977cf oxc: Add `oxc_napi` crate (#7612) (Boshen)

### Bug Fixes

- be2293a napi/transform: Respect `options.sourcemap` for id (#7590) (Kevin Deng 三咲智子)

### Refactor

- b4f3812 oxc_napi: Remove `source_map` - moved to its crate (#7614) (Boshen)

## [0.38.0] - 2024-11-26

- bb2c0c2 transformer: [**BREAKING**] Return `String` as error instead of OxcDiagnostic (#7424) (Boshen)

### Features

- 59e7e46 napi/transform: Add `TransformOptions::target` API (#7426) (Boshen)

### Refactor


## [0.36.0] - 2024-11-09

- 846711c transformer: [**BREAKING**] Change API to take a `&TransformOptions` instead of `TransformOptions` (#7213) (Boshen)

### Features

- b4258ee transformer: Add defaulted `Module::Preserve` option (#7225) (Boshen)

### Refactor

- fc86703 napi/transform: Change test files to TypeScript (#7221) (Boshen)

### Testing

- be819dd napi/transform: Add test for not default es transform (Boshen)

## [0.35.0] - 2024-11-04

### Bug Fixes

- d15e408 napi/transform: Fix 'typescript.declaration' option not working (#7012) (Boshen)
- dcdb9ea napi/transform: Fix test (Boshen)
- b188b4a transformer: Fix typescript globals being recognized as globals (#7100) (Boshen)

### Refactor

- 335eb38 ast_tools: Faster formatting Rust code (#6972) (overlookmotel)

## [0.32.0] - 2024-10-19

- 91c87dd codegen: [**BREAKING**] Remove `Codegen::enableSourceMap` API (#6452) (Boshen)

- 7645e5c codegen: [**BREAKING**] Remove CommentOptions API (#6451) (Boshen)

- 5200960 oxc: [**BREAKING**] Remove passing `Trivias` around (#6446) (Boshen)

### Refactor


## [0.31.0] - 2024-10-08

- 020bb80 codegen: [**BREAKING**] Change to `CodegenReturn::code` and `CodegenReturn::map` (#6310) (Boshen)

- 4f6bc79 transformer: [**BREAKING**] Remove `source_type` param from `Transformer::new` (#6251) (overlookmotel)

- afc3ccb napi/transform: [**BREAKING**] Rename `TransformOptions::react` to `jsx`. (#6211) (Boshen)

### Features

- abd3a9f napi/transform: Perform dce after define plugin (#6312) (Boshen)
- a0ccc26 napi/transform: Add `lang` option to change source type (#6309) (Boshen)
- f98e12c napi/transform: Add inject plugin (#6250) (Boshen)
- 291891e napi/transform: Add `define` option (#6212) (Boshen)
- 51a78d5 napi/transform: Rename all mention of React to Jsx; remove mention of `Binding` (#6198) (Boshen)
- 2f888ed oxc: Add napi transform options (#6268) (Boshen)
- 8729755 oxc,napi/transform: Napi/transform use oxc compiler pipeline (#6298) (Boshen)

### Bug Fixes

- 294da86 napi/transform: Fix index.d.ts (Boshen)

### Refactor

- 5b5daec napi: Use vitest (#6307) (Boshen)
- 58a8615 napi/transform: Remove context (#6306) (Boshen)
- 099ff3a napi/transform: Remove "Binding" from types; fix type error (#6260) (Boshen)
- 54c1c53 napi/transform: Remove a call on `TransformOptions::clone` (#6210) (Boshen)

## [0.30.5] - 2024-09-29

### Features

- 15552ac napi/transform: Display semantic error (#6160) (Boshen)
- f50fdcd napi/transform: Make react refresh option take a boolean (#6146) (Boshen)

### Bug Fixes

- f27d59f napi/transform: Remove confusing `jsx` option (#6159) (Boshen)

## [0.30.4] - 2024-09-28

### Bug Fixes

- 6f98aad sourcemap: Align sourcemap type with Rollup (#6133) (Boshen)

## [0.30.0] - 2024-09-23

### Features

- 84a5816 isolated_declarations: Add `stripInternal` (#5878) (Boshen)
- dfbde2c isolated_declarations: Print jsdoc comments (#5858) (Boshen)
- 3230ae5 semantic: Add `SemanticBuilder::with_excess_capacity` (#5762) (overlookmotel)

### Bug Fixes

- 127c881 napi/transform: Fix jsdoc links (#5886) (Boshen)
- 6c04fa1 napi/transform: Make isolated_declaration options optional (#5880) (Boshen)

## [0.29.0] - 2024-09-13

### Bug Fixes

- 608b7d3 napi/transformer: Refresh plugin doesn't work even after passing the refresh option (#5702) (Dunqing)

## [0.28.0] - 2024-09-11

- b060525 semantic: [**BREAKING**] Remove `source_type` argument from `SemanticBuilder::new` (#5553) (Boshen)

### Features

- e698418 napi/transform: Align output `SourceMap` with Rollup's `ExistingRawSourceMap` (#5657) (Boshen)
- aba9194 napi/transform: Export react refresh options (#5533) (underfin)

### Refactor


## [0.27.0] - 2024-09-06

### Bug Fixes

- ea7a52f napi/transform: Fix test (Boshen)

## [0.26.0] - 2024-09-03

- b1d0075 napi/transform: [**BREAKING**] Align output API `sourceText` -> `code` with babel (#5398) (Boshen)

### Features

- 72740b3 isolated_declaration: Support sourcemap option (#5170) (dalaoshu)
- 01c0c3e transformer: Add remaining options to transformer options (#5169) (Boshen)
- 0abfc50 transformer/typescript: Support `rewrite_import_extensions` option (#5399) (Dunqing)

## [0.25.0] - 2024-08-23

- ce4d469 codegen: [**BREAKING**] Remove const generic `MINIFY` (#5001) (Boshen)

### Features

- 4b49cf8 transformer: Always pass in symbols and scopes (#5087) (Boshen)

## [0.24.1] - 2024-08-10

### Bug Fixes

- 4d0b40a napi/transform: Fix wrong isolated declarations emit (Boshen)

## [0.24.0] - 2024-08-08

### Bug Fixes

- 01d85de napi/transform: Update napi files (Boshen)

### Refactor
- 9b51e04 Overhaul napi transformer package (#4592) (DonIsaac)

## [0.23.1] - 2024-08-06

### Refactor
- 9b51e04 Overhaul napi transformer package (#4592) (DonIsaac)

## [0.20.0] - 2024-07-11

### Features

- 725571a napi/transformer: Add `jsx` option to force parsing with jsx (#4133) (Boshen)

## [0.17.2] - 2024-07-08

### Features

- 720983a napi/transform: Allow setting `sourceType` to `transform` (#4113) (Boshen)

## [0.17.1] - 2024-07-06

### Bug Fixes

- 150f4d9 napi/transform: Display error with spanned messages (Boshen)

## [0.16.2] - 2024-06-30

### Refactor

- 5845057 transformer: Pass in symbols and scopes (#3978) (Boshen)

