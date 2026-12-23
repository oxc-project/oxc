# Changelog

All notable changes to this package will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0).

## [0.164.0] - 2026-12-21

### 💥 BREAKING CHANGES

- d2991ec transformer/decorators: [**BREAKING**] Lower decorators by default when a target is set (4/4) (#28882) (Dunqing)
- 1ef5475 transformer/decorators: [**BREAKING**] Handle class decorators that replace the class (3/4) (#29751) (Dunqing)
- 9bb753c allocator: [**BREAKING**] Size AST clones up front, sharing the source text (#30686) (Jerry Zhao)
- 1316daf ast,traverse,transformer,minifier: [**BREAKING**] Allocate `NodeIds` in `AstBuilder` (#31024) (Cameron)

### 🚀 Features

- ebec927 transformer/decorators: Lower `@dec` on class members and classes (2/4) (#29750) (Dunqing)
- 6378a9e transformer/decorators: Lower `accessor` fields without decorators (#29749) (Dunqing)
- cd10206 ast: Add `DummyAstBuilder` and migrate detached call sites (#31023) (Cameron)

### 🐛 Bug Fixes

- b81cae9 react_compiler: Fixes a bug in CowRadixTree that suppresses validations (#31791) (Joe Savona)
- 14a70e6 transformer/object-rest-spread: Preserve `__proto__` after a spread (#31733) (Cameron)
- 1cd09d8 transformer/optional-chaining: Isolate temporaries in parameter defaults (#23641) (Jerry Zhao)
- 2f1d600 transformer/typescript: Keep decorated field key IDs on emitted assignments (#31646) (Cameron)
- e99efb7 react-compiler: Outline captured closures across reactive scopes to prevent V8 context leaks (#31541) (lauren)
- 0f85391 codegen: Parenthesize destructuring assignments in argument lists (#31477) (Cameron)
- 4eb3753 codegen: Cover generated lines which no mapping reaches (#31388) (Dunqing)
- 30535c8 react_compiler: Preserve use() reads in nested callbacks (#31372) (Joe Savona)

### ⚡ Performance

- ff597d7 react_compiler: Unmemoized functions void downstream memoization (#31533) (Joe Savona)
- ba88f57 react-compiler: Keep temporary IR out of the AST arena (#31655) (lauren)
- 7ffe8cb react-compiler: Stop copying analysis state at every branch and loop (#31657) (lauren)
- 2b23d90 react-compiler,linter: Exit early on files without React code (#31661) (lauren)
- 5c9a5e4 react-compiler: Avoid cloning in codegen and prune the AST rewrite (#31656) (lauren)
- 00b5018 react-compiler: Skip passes that have nothing to do (#31660) (lauren)
- e5965c5 react-compiler: Avoid repeated work in type inference and validation (#31662) (lauren)
- cf580bb react-compiler: Speed up memo block and dependency analysis (#31659) (lauren)
- 0ea7b4b react-compiler: Remove per-function whole-file scans from lowering (#31658) (lauren)
- 8bde1a1 react-compiler: Fix exponential variable renaming and speed up SSA (#31652) (lauren)
- 9db4b16 transformer/class-properties: Skip initializer scans when names cannot clash (#31669) (Cameron)
- 40509cf transformer/jsx: Reuse attribute literals and avoid single-child arrays (#31667) (Cameron)
- a671901 transformer/react-refresh: Skip function bodies without candidate references (#31666) (Cameron)
- 60ccea3 transformer/react-refresh: Skip call exits without a pending signature (#31665) (Cameron)
- 8c94f44 transformer/jsx: Trim JSX text at line boundaries (#31664) (Cameron)
- f1a7f1d transformer: Skip expression entry hooks for unaffected nodes (#31641) (Cameron)
- 2f36fd2 transformer/react-refresh: Skip JSX binding collection without candidates (#31640) (Cameron)
- 2b19236 transformer: Skip statement hooks for unaffected statement kinds (#31630) (Cameron)
- 041ec22 transformer/react-jsx-source: Count JSX line breaks with sparse checkpoints (#31628) (Cameron)
- 28e3f09 transformer/react-jsx-source: Index JSX source positions on demand (#31627) (Cameron)
- ebcc072 transformer/styled-components: Skip hooks when no bindings are imported (#31626) (Cameron)

### 📚 Documentation

- 31bc807 agents: Scope compiler testing guidance to the owning crates (#31781) (Cameron)
- ea64c5d react_compiler: Document the convention against abbreviated names (#31728) (Cameron)

Full release notes: [0.164.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01640---2026-12-21)

## [0.163.0] - 2026-12-14

### 🐛 Bug Fixes

- 4d45707 transformer/optional-chaining: Preserve the receiver across reassignment (#31338) (Cameron)
- c0c026a react-compiler: Skip hoisting captured catch parameters (#31235) (Cameron)
- 38ace54 transformer/react-jsx-source: Use ECMAScript line breaks for JSX locations (#31228) (Cameron)
- 15eae4b transformer/object-rest-spread: Keep `var` in for loop heads (#29313) (Ashok Ram)
- 100302f transformer/legacy-decorator: Pass key of decorated fields lowered by target (#30958) (oxc-captain[bot])
- f6e1f2b react-compiler: Hoist temporary declarations from value blocks and for initializers (#31039) (Cameron)

Full release notes: [0.163.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01630---2026-12-14)

## [0.162.0] - 2026-12-07

### 💥 BREAKING CHANGES

- 614fe8f compat: [**BREAKING**] Precompute feature bitmasks on `EngineTargets` (#30683) (Cameron)
- 3d81e40 ast: [**BREAKING**] Add `Elision` to `ArrayPattern` elements (#30607) (Yuji Sugiura)
- 5b041eb ast: [**BREAKING**] Add `Elision` to `ArrayAssignmentTarget` elements (#30606) (Yuji Sugiura)

### 🚀 Features

- a662a80 react-compiler: Hoist pure outer-scope JSX prop literals out of nested functions (#30744) (Yagiz Nizipli)
- 05780b6 react-compiler: Publish Rust crates (#30655) (Boshen)
- cb6c366 transform-react: Report per-function compilation outcomes (#30568) (Boshen)
- b872ffa napi: Expose structured diagnostic codes (#30564) (Boshen)

### 🐛 Bug Fixes

- e6a7eab transformer/legacy-decorator: Emit `BigInt` metadata for negative bigint literal types (#30329) (oxc-captain[bot])
- c3463a7 codegen: Don't split call arguments for a comment inside the last argument (#30557) (Dunqing)
- 8a94651 react-compiler: Infer primitive binary operands for call results (#30828) (Cameron)
- ecdc5fc react-compiler: Respect nested opt-outs during outlining (#30567) (Boshen)
- 10e51f1 react-compiler: Report upstream Todos for BigInt and tagged templates in lint mode (#30563) (Boshen)
- 241dac4 linter/react: Lint files containing wrapped components (#30562) (Boshen)
- 7a2090f react-compiler: Preserve useMemo callback scope and execution (#30561) (Boshen)
- b6ed0f3 react-compiler: Do not infer a hook callback is called from a captured value's mutation (#30560) (Boshen)
- 4eb474a react-compiler: Report lowered useMemo callback parameters at their own span (#30559) (Boshen)

Full release notes: [0.162.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01620---2026-12-07)

## [0.161.0] - 2026-11-30

### 💥 BREAKING CHANGES

- b7dd935 ast: [**BREAKING**] Split object methods into `ObjectMethodProperty` (#29951) (Cameron)

### 🚀 Features

- 746ad93 transformer: Expose `Helper::ALL` and check `@oxc-project/runtime` ships every helper (#30250) (Dunqing)
- 697a09b transformer: Expose whether env options lower any JavaScript syntax (#30251) (Dunqing)

### 🐛 Bug Fixes

- 0f7b19f transformer/class-properties: Map private name storage declarations to their source (#30552) (Dunqing)
- c7d3f6b napi/minify, napi/transform: Do not produce codeframe for options errors (#30431) (overlookmotel)
- 4b63792 napi: Type source map `sources` as `Array<string | null>` (#30344) (Cameron)
- ab59476 transformer: Map lowered auto-accessors and class field initializers to their source (#30326) (Dunqing)
- 56b8f4f transformer/legacy-decorator: Evaluate computed keys of decorated `declare` fields (#30264) (Dunqing)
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
- a7ea78b transformer: Keep classes whose decorators are preserved (#29748) (Dunqing)
- 5ece804 transformer/async-to-generator: Remove leading digits from inferred function names (#29816) (YT)
- b6ff506 react-compiler: Do not treat the receiver of a JSX ref property load as a ref (#29754) (Boshen)
- 2f6a11f semantic: Keep catch parameters in the catch clause scope (#29635) (Dunqing)
- d59aa8e transformer/legacy-decorator: Apply static member decorators last (#27744) (Yunus Ozen)
- 97307e3 transformer/legacy-decorator: Emit `String`/`Number` metadata for enums declared after the class (#29724) (Max Schwenk)
- 3586c66 transformer: Preserve object rest assignment evaluation (#29645) (Boshen)
- 279185a react-compiler: Ignore ESLint suppressions when hooks and memo validations are enabled (#29655) (Boshen)
- f22757c transformer/class-properties: Preserve receivers in TS-wrapped private calls (#29684) (camc314)
- 0e1ef65 transformer/exponentiation-operator: Scope default parameter temporaries (#29685) (camc314)

### ⚡ Performance

- 892f086 various: Avoid copying source text in `OxcDiagnostic::render_with_source_code` callers (#29850) (overlookmotel)

### 📚 Documentation

- 3ff249b skills: Share PR title guidance with triagebot (#29980) (Cameron)
- 1da6ea8 skills: Merge PR guidance into pr-guide skill (#29866) (Dunqing)

Full release notes: [0.160.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01600---2026-11-23)

## [0.157.0] - 2026-11-02

### 🚀 Features

- 8dd67a6 transform-react: Expose TypeScript transform options (Tomas Särnhammar)

## [0.156.0] - 2026-10-27

### 🐛 Bug Fixes

- def47b8 react-compiler: Keep manual memoization as written when its dependencies can't be honoured (#28101) (Dunqing)

## [0.152.0] - 2026-09-28

### 🚀 Features

- 3255b89 transform-react: Add `reportDiagnostics` option to expose recoverable React Compiler diagnostics (#26624) (Jack)
- f585cb4 napi: Add threadless WASI builds (#26898) (Boshen)

## [0.148.0] - 2026-08-31

### 🐛 Bug Fixes

- e74de61 transform-react: Match Babel diagnostic reporting (#26128) (Boshen)

## [0.145.0] - 2026-08-18

### 🐛 Bug Fixes

- 345f981 react_compiler: Skip node_modules by default (#25859) (Boshen)
- dec0a86 react-compiler: Standardize diagnostics (#25702) (Boshen)
- c5f188a react-compiler: Use Babel v1 validation defaults (#25676) (Boshen)
- db44651 napi: Disable reuseWorker in browser bindings (#25640) (leaysgur)
- ce35d47 react_compiler: Preserve JSX import source pragmas (#25592) (Boshen)
- 8d7f9cf react_compiler: Honor eslint suppressions (#25394) (Boshen)

### 📚 Documentation

- 627466e transform-react: Document all options (#25800) (Boshen)

## [0.144.0] - 2026-08-10

### 🚀 Features

- 9a37c41 napi: Restructure React transform options (#25326) (Boshen)

### 🐛 Bug Fixes

- 9d19ab3 transform_react: Downgrade nonfatal compiler diagnostics (#25418) (Boshen)
- 937825c react_compiler: Disable exhaustive memo validation by default (#25417) (Boshen)
- 7d8a9b5 react_compiler: Preserve hook spans for React Refresh (#25393) (Boshen)

## [0.143.0] - 2026-08-03

### 🚀 Features

- 85d0f4d napi: Add React Compiler transform binding (#24934) (Boshen)

### 🐛 Bug Fixes

- 5d8ccf5 react_compiler: Preserve nonfatal diagnostics (#25066) (Boshen)
- d349e4a react_compiler: Match eslint suppression gating (#25068) (Boshen)

# Changelog

All notable changes to this package will be documented in this file.
