# Changelog

All notable changes to this package will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0).

## [0.165.1] - 2026-12-28

No significant changes.

Full release notes: [0.165.1](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01651---2026-12-28)

## [0.165.0] - 2026-12-28

### 🐛 Bug Fixes

- c947a2e codegen: Align leading asterisks in multiline block comments (#32327) (Cameron)

Full release notes: [0.165.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01650---2026-12-28)

## [0.164.0] - 2026-12-21

### 💥 BREAKING CHANGES

- 9bb753c allocator: [**BREAKING**] Size AST clones up front, sharing the source text (#30686) (Jerry Zhao)
- 1316daf ast,traverse,transformer,minifier: [**BREAKING**] Allocate `NodeIds` in `AstBuilder` (#31024) (Cameron)

### 🐛 Bug Fixes

- b81cae9 react_compiler: Fixes a bug in CowRadixTree that suppresses validations (#31791) (Joe Savona)
- e99efb7 react-compiler: Outline captured closures across reactive scopes to prevent V8 context leaks (#31541) (lauren)
- 0f85391 codegen: Parenthesize destructuring assignments in argument lists (#31477) (Cameron)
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

### 📚 Documentation

- ea64c5d react_compiler: Document the convention against abbreviated names (#31728) (Cameron)

Full release notes: [0.164.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01640---2026-12-21)

## [0.163.0] - 2026-12-14

### 🐛 Bug Fixes

- c0c026a react-compiler: Skip hoisting captured catch parameters (#31235) (Cameron)
- f6e1f2b react-compiler: Hoist temporary declarations from value blocks and for initializers (#31039) (Cameron)

Full release notes: [0.163.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01630---2026-12-14)

## [0.162.0] - 2026-12-07

### 💥 BREAKING CHANGES

- 3d81e40 ast: [**BREAKING**] Add `Elision` to `ArrayPattern` elements (#30607) (Yuji Sugiura)
- 5b041eb ast: [**BREAKING**] Add `Elision` to `ArrayAssignmentTarget` elements (#30606) (Yuji Sugiura)

### 🚀 Features

- a662a80 react-compiler: Hoist pure outer-scope JSX prop literals out of nested functions (#30744) (Yagiz Nizipli)
- 05780b6 react-compiler: Publish Rust crates (#30655) (Boshen)
- cb6c366 transform-react: Report per-function compilation outcomes (#30568) (Boshen)

### 🐛 Bug Fixes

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

Full release notes: [0.161.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01610---2026-11-30)

## [0.160.0] - 2026-11-23

### 💥 BREAKING CHANGES

- b90b3aa ast: [**BREAKING**] Remove `base` field from `NumericLiteral` and `BigIntLiteral` (#29919) (overlookmotel)

### 🐛 Bug Fixes

- b6ff506 react-compiler: Do not treat the receiver of a JSX ref property load as a ref (#29754) (Boshen)
- 2f6a11f semantic: Keep catch parameters in the catch clause scope (#29635) (Dunqing)
- 279185a react-compiler: Ignore ESLint suppressions when hooks and memo validations are enabled (#29655) (Boshen)

Full release notes: [0.160.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01600---2026-11-23)

## [0.159.0] - 2026-11-16

### 🚀 Features

- 061becc react-compiler: Support logical assignment operators (#29137) (Yagiz Nizipli)

### 🐛 Bug Fixes

- 4b86eba react-compiler: Do not report hoisted function declaration initializer as access before declaration (#29641) (Boshen)
- 9085be1 react-compiler: Only report zero-argument new Date in render body (#29419) (Boshen)
- 9f465fd react-compiler: Preserve ref mutation hints (#28553) (Nash Aschenbath)
- f37f271 react-compiler: Resolve computed dependencies in merged memo scopes (#29376) (camc314)
- 6e6bd61 react-compiler: Avoid invariants for catch phis and ref-free callbacks (#29018) (camc314)

## [0.143.0] - 2026-08-03

### 💥 BREAKING CHANGES

- 1bdedd1 ast: [**BREAKING**] Introduce `ExportDeclaration`, `ExportFromDeclaration` (#25095) (camc314)
- c917f20 ast: [**BREAKING**] Introduce `ArrowFunctionBody` enum (#24987) (camc314)
- 7e1199c ast: [**BREAKING**] Remove conversion to `Box` from AST builder methods (#25038) (overlookmotel)

### 🐛 Bug Fixes

- 5d8ccf5 react_compiler: Preserve nonfatal diagnostics (#25066) (Boshen)
- d349e4a react_compiler: Match eslint suppression gating (#25068) (Boshen)
- 0dc16ba react_compiler: Track catch block declarations (#25067) (Boshen)

### ⚡ Performance

- 7251e52 react_compiler: Avoid large types on stack (#25037) (overlookmotel)

## [0.142.0] - 2026-07-27

### 🐛 Bug Fixes

- 9d7745a react-compiler: Preserve warning bailouts (#24935) (Boshen)

### ⚡ Performance

- 98f2ecb react_compiler: Compare value set pointers before probing in state merge (#24805) (Marius Schulz)

## [0.141.0] - 2026-07-20

### 💥 BREAKING CHANGES

- 54cc121 ast: [**BREAKING**] Split `MetaProperty` into `ImportMeta` and `NewTarget` (#24557) (camc314)

### ⚡ Performance

- ba35a0d react_compiler: Use IndexVec for dense id-keyed maps (#24549) (Boshen)
- b685062 react_compiler: Keep small hot-path collections inline (#24514) (Marius Schulz)
- 7808a6e react_compiler: Make aliasing effects cheap to intern and clone (#24506) (Marius Schulz)
- 3a36f2a react_compiler: Store AbstractValue reasons as a u16 bitmask (#24480) (Boshen)
- 1c96753 react_compiler: Use FxHashMap for the lookup-only aliasing node map (#24490) (Boshen)

## [0.140.0] - 2026-07-13

### 🚀 Features

- a3a39f9 react_compiler: Implement enableEmitHookGuards codegen (#24329) (Boshen)

### ⚡ Performance

- dce0f29 react_compiler: Replace all compiled functions in a single AST walk (#24403) (Boshen)

## [0.139.0] - 2026-07-06

### 🐛 Bug Fixes

- d966d0b react_compiler: Remove clippy allows (#24168) (Boshen)
- 854ef8d react_compiler: Compile generic functions instead of over-bailing on type-param hoisting (#24158) (Boshen)
- 093586c react_compiler: Align memoization cache-slot allocation with Babel (#24157) (Boshen)
- 09c8f59 react_compiler: Normalize snapshot fixture paths (#24142) (camc314)
- f13df97 react_compiler: Drop stray empty statement from catch bindings (#24133) (Boshen)
- cb2a505 react_compiler: Codegen destructuring reassignment targets (#24131) (Boshen)
- b82c394 react_compiler: Propagate codegen invariants instead of emitting empty bodies (#24128) (Boshen)
- 5771982 react_compiler: Render unchanged programs as source in fixture snapshots (#24129) (Boshen)
- 4e9194f react_compiler: Lower `delete obj.prop` to Property/ComputedDelete (#24123) (Boshen)

### ⚡ Performance

- bf1a151 react_compiler: Compile out debug printers (#24184) (Boshen)
- e4b708b react_compiler: Skip compiled files before prefilters (#24171) (Boshen)

## [0.138.0] - 2026-06-29

### 🚀 Features

- f2091b3 ast: Unify old and new `AstBuilder`s (#23875) (overlookmotel)

### ⚡ Performance

- 3ea9304 react_compiler: Use faster API to arena allocate strings (#23849) (overlookmotel)

### 📚 Documentation

- 3d61dea all: Correct capitalization in comments (#23887) (overlookmotel)

## [0.137.0] - 2026-06-18

### 🐛 Bug Fixes

- 20375f9 react_compiler: Keep imports referenced only by a computed key (#23586) (Boshen)

### ⚡ Performance

- 488b382 react_compiler: Borrow binding names in prefilter instead of allocating (#23471) (Yunfei He)

## [0.136.0] - 2026-06-15

### 🚀 Features

- 1490a0a linter/react: Implement react-compiler rule (#23202) (Boshen)
- ec266bb transformer: Run React Compiler as a feature-gated transform pass (#23201) (Boshen)

### 🐛 Bug Fixes

- de38a3f react_compiler: Keep imports referenced only by a local re-export (#23176) (Boshen)

## [0.135.0] - 2026-06-08

### 🚀 Features

- b846ab2 react_compiler: Integrate the Rust port of the React Compiler (#22942) (Boshen)

