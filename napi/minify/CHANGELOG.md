# Changelog

All notable changes to this package will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0).

## [0.165.1] - 2026-12-28

No significant changes.

Full release notes: [0.165.1](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01651---2026-12-28)

## [0.165.0] - 2026-12-28

### 🚀 Features

- 5617712 minifier: Share repeated local reads across outer binding writes (#32430) (Cameron)
- 5a2c5c2 minifier: Substitute stable IIFE arguments in direct typeof checks (#32422) (Cameron)
- 236c386 minifier: Shorten void arrow expressions to block bodies (#32311) (Cameron)
- 3c44748 minifier: Inline small functions when the estimated output shrinks (#32067) (Cameron)
- cf3092d minifier: Lift sequence expressions out of returned arrays (#32190) (Cameron)
- 22c18b4 minifier: Remove write-only assignments to strict mode parameters (#32189) (Cameron)
- ad65506 ecmascript: Treat known global reads through `globalThis` as pure (#31976) (Dunqing)
- 5a9dfc6 minifier: Inline returned IIFEs and handle missing or extra arguments (#32024) (Cameron)
- 19308fe minifier: Inline stable aliases in CommonJS and non-strict functions (#31750) (Cameron)
- 4ff2e35 minifier: Drop `if` kept only for hoisted `var`s in dead branches (#31943) (Dunqing)

### 🐛 Bug Fixes

- 56a7a3a parser: Preserve comments around parenthesized type predicates (#32469) (Cameron)
- da0a410 codegen: Preserve private `in` comments and move final operand line comments after `return` statements (#32468) (Cameron)
- e0df8e9 parser: Keep comments on expressions and types when stripping parentheses (#32460) (Cameron)
- 380da9d codegen: Keep legal comments inline before using bindings (#32466) (Cameron)
- fe28af6 codegen: Keep legal comments inline after async in arrow functions (#32465) (Cameron)
- da1a304 codegen: Keep comments after the class keyword in class expressions (#32461) (Cameron)
- a91f78b codegen: Keep object properties valid around commented shorthand values (#32459) (Cameron)
- cf12116 codegen: Separate JSX from less-than operators when minifying (#32456) (Cameron)
- edb9fc9 codegen: Stabilize switch case comment indentation after DCE (#32448) (Cameron)
- aed241c minifier: Preserve sloppy arrow scopes around direct eval (#32439) (Cameron)
- e39ec05 codegen: Retain trailing comments on object property values (#32413) (Cameron)
- e72a83a minifier: Require a mutable incrementing index for arguments copy loops (#32409) (Cameron)
- 51303dc minifier: Retain property writes observed through complex receivers (#32346) (Cameron)
- c947a2e codegen: Align leading asterisks in multiline block comments (#32327) (Cameron)
- 3b1e6e0 codegen: Preserve comments after modifiers in exported TypeScript declarations (#32326) (Cameron)
- a110cb3 codegen: Keep trailing statement comments inline (#32320) (Cameron)
- f0e6688 minifier: Preserve nested optional chain boundaries in null checks (#32288) (Cameron)
- 4cc4fef codegen: Parenthesize TypeScript casts before less-than comparisons (#32292) (Cameron)
- cad1b08 minifier: Preserve direct eval calls when folding null checks (#32290) (Cameron)
- 525da0b semantic: Prevent member write flags from leaking into sequence prefixes and unary operands (#32289) (Cameron)
- 75cd430 codegen: Disambiguate arrow functions in minified TypeScript conditionals (#32282) (Cameron)
- 3f77fc3 ecmascript: Preserve `TypedArray.of` calls that throw during element conversion (#32270) (Cameron)
- 3e59106 codegen: Keep comments inline before break and continue labels (#32199) (Cameron)
- e684792 codegen: Preserve trailing comments after a hashbang (#32194) (Cameron)
- 13d6e06 minifier: Preserve early reads through mapped CommonJS arguments (#32192) (Cameron)
- 3a37c6d codegen: Print comments around array holes as a single group (#32060) (Cameron)
- 438ff17 codegen: Avoid double parentheses around commented `yield` sequences (#32057) (Cameron)
- 00398bc codegen: Print adjacent operand comments as a single group (#32051) (Cameron)
- 6357257 codegen: Preserve comments after trailing commas in TypeScript enums and tuple types (#32049) (Cameron)
- f9be191 codegen: Keep trailing comments inside parenthesized assignments (#32036) (Cameron)
- 05df585 codegen: Keep trailing comments inside parenthesized callees (#32034) (Cameron)
- 02f7ca6 codegen: Keep comments inside parenthesized sequence expressions in JSX (#32032) (Cameron)
- ba2af30 codegen: Keep comments inside parenthesized sequence expressions in arrays (#32030) (Cameron)
- 6933e24 codegen: Preserve comments after trailing commas in TypeScript type parameter lists (#32025) (Cameron)
- e0fdf9e codegen: Preserve comments around TypeScript type parameter modifiers (#32022) (Cameron)
- 3c79417 codegen: Preserve dangling comments in `else if` chains (#32020) (Cameron)
- 30affc9 codegen: Keep arrow parameter parentheses when comments break the line (#32019) (Cameron)
- d0f54eb minifier: Preserve getter order in array `concat` chains (#32012) (Cameron)
- 4e915be codegen: Keep leading comments with PURE calls after `throw` (#32001) (Cameron)
- 4ee45e1 codegen: Keep trailing comments inside wrapped `yield` arguments (#32000) (Cameron)
- 0534001 codegen: Keep trailing comments inside wrapped binary expressions (#31999) (Cameron)
- 874ba07 minifier: Preserve captured `var` reads across `await` and `yield` (#31998) (Cameron)
- 5da3a84 minifier: Preserve loop body bindings when folding `if` into `for` (#31986) (Cameron)
- 6a52788 minifier: Keep method calls unbound when folding conditionals to optional chains (#31985) (Cameron)
- 76dc0b7 minifier: Keep conditions on a `for-in` variable with a falsy initializer (#31964) (Dunqing)
- 6d02a8d minifier: Drop unreferenced dead `using` declarations (#31959) (Dunqing)
- 49061f6 minifier: Keep declarations that an unreachable export needs (#31716) (Sebastian)
- 97ccf41 minifier: Don't move variables of functions out of dead code (#31717) (Sebastian)
- ee49547 codegen: Avoid trailing spaces after object property colons (#31926) (Cameron)

### ⚡ Performance

- c92dd8a mangler: Generate nested label names on demand (#32462) (Cameron)
- 1637d2e codegen: Inline empty comment slot checks (#32446) (Cameron)
- d944b1c minifier: Avoid repeated reference scans in symbol mutation checks (#32435) (Cameron)
- 9750bba minifier: Skip the IIFE helper for non-call expressions (#32438) (Cameron)
- 5cc1b13 codegen: Pack source map UTF-16 columns into 16-byte blocks (#32399) (Cameron)
- 4aaa513 codegen: Track generated UTF-16 columns in a single pass (#32398) (Cameron)
- e4721e4 minifier: Reuse the statement buffer for single-statement lists (#32375) (Cameron)
- d232e04 codegen: Bound backward source map line searches (#32368) (Cameron)
- 048e5b0 codegen: Reuse trimmed lines when aligning block comments (#32335) (Cameron)
- 07aee70 syntax: Use memchr3 to find line terminators (#32334) (Cameron)
- 2b559e0 minifier: Keep computed property rewrites out of the hot expression visitor (#32217) (Cameron)
- 2ba6bee minifier: Consume conditional branches when merging calls and assignments (#32214) (Cameron)
- 9cfcfcd minifier: Move retained operands and track discarded references directly (#32213) (Cameron)
- 2dc97fa minifier: Move operands and statement bodies through in-place rewrites (#32212) (Cameron)
- b68cec3 minifier: Remove newly unused functions in the same pass (#32188) (Cameron)
- 292e5fb codegen: Skip byte comparisons for borrowed source map names (#32003) (Cameron)
- 748953c codegen: Write commas and optional spaces together (#31996) (Cameron)
- d0db66a codegen: Move multiline and quoted argument printing off the hot path (#31981) (Cameron)
- e95b661 codegen: Print common call arguments directly (#31977) (Cameron)
- bfd59e4 codegen: Print static member operands directly in call and member chains (#31910) (Cameron)

### 📚 Documentation

- fafee83 codegen: Clarify comment placement rules for both printers (#32464) (Cameron)
- 6fda96c minifier: Document the side-effect assumption for `typeof` on global identifiers (#32386) (Cameron)
- 491bdde minifier: Require agents to check assumptions before proposing fixes (#32381) (Cameron)
- beccc4f minifier: Clarify the TDZ assumption in AGENTS.md (#32045) (Cameron)

Full release notes: [0.165.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01650---2026-12-28)

## [0.164.0] - 2026-12-21

### 💥 BREAKING CHANGES

- 9bb753c allocator: [**BREAKING**] Size AST clones up front, sharing the source text (#30686) (Jerry Zhao)
- 1316daf ast,traverse,transformer,minifier: [**BREAKING**] Allocate `NodeIds` in `AstBuilder` (#31024) (Cameron)
- 2390e12 syntax,ast: [**BREAKING**] Add arena-backed `NodeIdCounter` to Program (#31021) (Cameron)

### 🚀 Features

- b2a46fc minifier: Fold common conditional expressions (#31731) (Dunqing)
- 5a74bcf minifier: Merge consecutive exported declarations (#31708) (Dunqing)
- e2b1c2c minifier: Avoid duplicating retained constants (#31706) (Dunqing)
- f8beeed minifier: Inline `this`, sequences and assignments in binary IIFEs (#31755) (Cameron)
- a94c766 minifier: Inline stable arguments in multi-parameter IIFEs (#31754) (Cameron)
- a95a532 minifier: Fold redundant operands in nullish coalescing chains (#31780) (Cameron)
- ca17b68 minifier: Drop unused wrappers and collections with safe arguments (#31767) (Cameron)
- 399fd41 minifier: Fold logical expressions that read the same binding twice (#31751) (Cameron)
- 3036525 minifier: Drop unused writes from returned compound assignments (#31749) (Cameron)
- 66cb5c0 minifier: Inline IIFE arguments used as both binary operands (#31748) (Cameron)
- 8343120 minifier: Inline arrow IIFEs that reuse a stable argument (#31746) (Cameron)
- 1e59bfe minifier: Fold numeric identities with string literals (#31742) (Cameron)
- 8bb9332 minifier: Drop redundant switch cases that only break (#31740) (Cameron)
- 8805f71 minifier: Extract common trailing expressions from conditional branches (#31739) (Cameron)
- 9467bfa minifier: Merge conditional `new` expressions with the same constructor (#31738) (Cameron)
- fcedaef minifier: Unwrap `do...while` loops with a statically falsy condition (#31736) (Cameron)
- b5eef51 minifier: Fold single-case switches with non-literal tests (#31737) (Cameron)
- 18b34cb minifier: Fold `Object.keys` calls on literals (#31735) (Cameron)
- 4ea30a1 minifier: Remove empty `finally` blocks without a `catch` (#31734) (Cameron)
- 23d3040 minifier: Honor `@__NOINLINE__` on call expressions (#31295) (Cameron)
- 9b14934 minifier: Fold property reads on object literals (#31697) (Cameron)
- 7858c4c codegen: Preserve `@__NOINLINE__` annotations on call expressions (#31679) (Cameron)
- 1dfdf56 minifier: Prune unused object properties when arrow functions are read (#31676) (Cameron)
- a5fe6c7 minifier: Remove unused methods and function properties from read-only objects (#31675) (Cameron)
- f5ef29a minifier: Inline constant properties of read-only object literals (#31562) (Cameron)
- 3b9c30f minifier: Remove unused properties from read-only object literals (#31521) (Cameron)
- 1ce58a5 minifier: Fold `Array.prototype.reverse` calls on array literals (#31619) (Cameron)
- 27616f3 minifier: Fold constant `String.prototype.endsWith` calls (#31612) (Cameron)
- 10e2c84 minifier: Inline single-use arrow initializers at call sites (#31557) (Cameron)
- 5f38bcd minifier: Fold constant `String.prototype.includes` calls (#31555) (Cameron)
- 8d69390 minifier: Fold `includes` on constant arrays (#31553) (Cameron)
- 72e8f84 minifier: Fold `indexOf` and `lastIndexOf` on constant arrays (#31529) (Cameron)
- a4ffb1a minifier: Fold constant `String.prototype.at` calls (#31528) (Cameron)
- a40b88b minifier: Fold constant `String.prototype.codePointAt` calls (#31527) (Cameron)
- 5372330 minifier: Fold indexed `split` calls on string literals (#31524) (Cameron)
- 62e4da2 minifier: Fold constant `String.fromCodePoint` calls (#31476) (Cameron)
- d3b4f12 napi/minify: Add comment preservation options (#28927) (Filip Sobol)
- cd10206 ast: Add `DummyAstBuilder` and migrate detached call sites (#31023) (Cameron)
- 6d6bf1d mangler: Reuse short import names to avoid unnecessary aliases (#31400) (Cameron)
- 9f7725f minifier: Inline single-use var initializers derived from stable primitives (#31410) (Cameron)
- 0ce6280 mangler: Widen two-character binding name groups for large slot counts (#31399) (Cameron)
- 14edcc8 minifier: Inline readonly var constants in sloppy functions (#31398) (Cameron)
- fd0467a minifier: Inline aliases of initialized locals and hoisted functions (#31386) (Cameron)
- 1eb2d84 minifier: Inline single-use functions and static block constants in class bodies (#31385) (Cameron)
- a1153a5 minifier: Inline local aliases of function parameters with multiple reads (#31381) (Cameron)
- 2c37ebc minifier: Remove the expression limit for nested function inlining (#31380) (Cameron)
- 9eaef34 minifier: Inline hoisted var constants when readers are only reachable after initialization (#31378) (Cameron)
- e6c1382 minifier: Inline single-use functions in conditional callees (#31376) (Cameron)
- b404f36 minifier: Remove the statement limit for nested function inlining (#31364) (Cameron)
- 2cab12d minifier: Inline numeric constants by printed length and read count (#31367) (Cameron)
- 7ad95ab minifier: Rename shadowing locals and parameters when inlining functions (#31363) (Cameron)
- b06a038 minifier: Fuse expression statements across hoisted function declarations (#31362) (Cameron)
- 901d38d minifier: Inline single-use var function initializers into nested calls (#31359) (Cameron)
- 2ad708d minifier: Unwrap IIFEs that write a property and reuse the argument (#31358) (Cameron)
- 577b5f3 minifier: Unwrap two-argument property assignment IIFEs (#31355) (Cameron)
- 29b1f90 minifier: Collapse assignments into computed keys of property writes (#31350) (Cameron)

### 🐛 Bug Fixes

- c38cb16 codegen: Keep trailing argument comments on the comma line (#31907) (Cameron)
- be7e541 parser: Keep comments on nested parenthesized assignment targets (#31906) (Cameron)
- baa39c2 codegen: Preserve comments in TypeScript conditional types (#31895) (Cameron)
- 636ae91 codegen: Preserve operand comments when parentheses are stripped (#31893) (Cameron)
- 57362f9 codegen: Print leading comments on assignment targets (#31887) (Cameron)
- b4ae628 codegen: Preserve comments in prefix and postfix update expressions (#31884) (Cameron)
- 9fff07d codegen: Preserve comments between `abstract` and `new` in constructor types (#31880) (Cameron)
- c4c7353 codegen: Keep comments from turning class modifiers into fields (#31878) (Cameron)
- ef3486e codegen: Preserve comments in function expressions and meta properties (#31872) (Cameron)
- 93cf16b codegen: Keep comments with expressions, declarations, and signatures (#31869) (Cameron)
- 731acf4 codegen: Keep comments with return, throw, and yield operands (#31866) (Cameron)
- 1e401e4 codegen: Preserve comments around assignments and expression statements (#31865) (Cameron)
- e3b5380 codegen: Keep comments between expression operands (#31864) (Cameron)
- c9cbb0e codegen: Preserve comments in member access and calls (#31862) (Cameron)
- 067f85c codegen: Keep comments with classes and decorators (#31861) (Cameron)
- 9109a36 codegen: Preserve comments in destructuring patterns and parameter lists (#31859) (Cameron)
- 8717dc4 codegen: Print comments inside imports and exports (#31858) (Cameron)
- f6f5551 codegen: Keep comments in control-flow statements and loop headers (#31857) (Cameron)
- 072aa35 codegen: Keep comments with directives and the first string statement (#31855) (Cameron)
- c20e1d8 codegen: Keep trailing comments inside parenthesized expressions (#31854) (Cameron)
- 50016ac codegen: Retain type annotation comments when parentheses are stripped (#31849) (Cameron)
- 821590b codegen: Keep trailing comments with JSX elements and fragments (#31848) (Cameron)
- 1eac2aa codegen: Keep comments in TypeScript signatures and named tuple members (#31844) (Cameron)
- 4add02e codegen: Keep retained comments in place when minifying whitespace (#31843) (Cameron)
- 3a8ccb0 codegen: Keep comments in place in TypeScript declarations, types and assertions (#31841) (Cameron)
- b456467 minifier: Preserve bundler annotations when inlining dynamic import arguments (#31839) (Cameron)
- 23146c2 codegen: Keep comments inside JSX fragments, tags and expressions (#31838) (Cameron)
- e7ddc4b codegen: Keep trailing comments inside JSX opening tags (#31835) (Cameron)
- c7b2bac codegen: Keep comments in TypeScript module `with` clauses (#31834) (Cameron)
- b4fba99 codegen: Print comments inside TypeScript declarations and members (#31832) (Cameron)
- c90007b codegen: Keep comments inline in TypeScript types (#31830) (Cameron)
- 682e1d0 codegen: Print TypeScript type annotation comments in place (#31829) (Cameron)
- 8d992cb codegen: Preserve comments using node IDs (#31578) (Cameron)
- 02eb3e2 minifier: Preserve leading legal comments when removing statements (#31643) (Cameron)
- 6fd356c minifier: Preserve shorthand `__proto__` when folding object spreads (#31810) (Cameron)
- 3f081c9 ecmascript: Preserve throwing coercions and `Error` cause getters (#31766) (Cameron)
- 247327b minifier: Check the outer constructor in nested `new` expressions (#31765) (Cameron)
- d43963c ecmascript: Preserve throws for invalid typed array lengths (#31764) (Cameron)
- f51c715 ecmascript: Preserve throws for invalid `WeakMap` and `WeakSet` keys (#31757) (Cameron)
- b90ffcd minifier: Fold updates into nested sequence expressions (#31741) (Cameron)
- 13a5604 minifier: Record a change when marking `new RegExp` or `new ArrayBuffer` pure (#31462) (Dunqing)
- d225ce3 minifier: Collapse trailing assignments across nested sequence boundaries (#31588) (Cameron)
- ab33eed minifier: Merge leading assignments in nested sequences into declarations (#31585) (Cameron)
- 53d5596 minifier: Escape control characters in rebuilt template raw text (#31548) (Dunqing)
- eaa004a codegen: Parenthesize destructuring arguments in minified output (#31480) (Cameron)
- 0f85391 codegen: Parenthesize destructuring assignments in argument lists (#31477) (Cameron)
- a0c3962 codegen: Parenthesize `as` expressions before bitwise OR and AND (#31475) (Cameron)
- c5f5c29 minifier: Keep private names in computed keys within class scope (#31441) (Cameron)
- 0a58240 parser: Only apply `PURE` comments before parentheses to a lone call (#30585) (Dunqing)
- 1592a3b minifier: Respect shadowed `window` and `NaN` bindings (#31438) (Cameron)
- 135d95b napi: Accept a RegExp from another realm (#31424) (Dunqing)
- 4eb3753 codegen: Cover generated lines which no mapping reaches (#31388) (Dunqing)
- abd7ae6 minifier: Preserve potentially nonterminating loops when inlining IIFEs (#31248) (Cameron)
- 5e6a5c7 minifier: Preserve the array binding when rewriting arguments copy loops (#31382) (Cameron)

### ⚡ Performance

- c968441 codegen: Skip identifier spacing checks after member access dots (#31909) (Cameron)
- fe75de4 codegen: Speed up source map column tracking for short ASCII runs (#31905) (Cameron)
- 9a1ea31 codegen: Avoid duplicate postfix source mappings during expression dispatch (#31888) (Cameron)
- 3fdf7be codegen: Skip redundant trailing comment checks in call and member chains (#31886) (Cameron)
- d70f940 codegen: Avoid redundant comment checks when printing arguments (#31885) (Cameron)
- 49fcf22 codegen: Skip parentheses handling for plain binary operands (#31883) (Cameron)
- 38d4d47 codegen: Move ASCII-only identifier escaping out of the inline printer (#31881) (Cameron)
- c309c4f codegen: Skip callee span traversal when source maps are disabled (#31879) (Cameron)
- f2906b1 codegen: Print uncommented object keys directly (#31876) (Cameron)
- 2de6b7c codegen: Skip comment handling for plain call and member operands (#31875) (Cameron)
- b6443b5 codegen: Move uncommon comment lookups and printing off the hot path (#31874) (Cameron)
- a70a393 codegen: Track live comment owners during printing (#31624) (Cameron)
- 4746699 minifier: Bound string fold allocation (#31707) (Dunqing)
- fcb2cf6 codegen: Cache the last ASCII line range for source maps (#31696) (Cameron)
- 2979324 codegen: Check short identifiers for ASCII in overlapping words (#31694) (Cameron)
- d5b3bf5 minifier: Keep IIFE helpers out of line during traversal (#31682) (Cameron)
- 311c948 minifier: Skip rebuilding empty and simple single-statement lists (#31681) (Cameron)
- 8f40664 minifier: Store persistent symbol metadata in an ArenaVec (#31536) (Cameron)
- fdc38d2 mangler: Defer slot liveness for wide root scopes (#31522) (Cameron)
- 28d067d minifier: Skip call purity lookups when no functions are annotated (#31535) (Cameron)
- 3b3b23b minifier: Short-circuit operand type checks in equality comparisons (#31534) (Cameron)
- b846646 mangler: Skip slot liveness walks for scopes without nested bindings (#31517) (Cameron)
- b9a4290 mangler: Store slot symbols in a flat buffer (#31516) (Cameron)
- cb48845 mangler: Reduce lookups for reserved and kept names (#31515) (Cameron)
- 898c635 mangler: Skip sorting when all binding names have the same length (#31412) (Cameron)
- 697313a mangler: Process name batches in place (#31411) (Cameron)
- 63147e1 codegen: Reserve one source map token per 8 source bytes (#31379) (Jerry Zhao)
- 17bdfcc minifier: Resolve name conflicts during function inlining (#31373) (Cameron)
- 026014e mangler: Favor reusable slots for sibling parameters in wide scopes (#31366) (Cameron)
- 7060a2f mangler: Allocate slot liveness bitsets only for nonlocal uses (#31322) (Cameron)

### 📚 Documentation

- 31bc807 agents: Scope compiler testing guidance to the owning crates (#31781) (Cameron)
- 6e69dd6 agents: Document codegen integration tests and fixture prerequisites (#31700) (Cameron)
- e437148 minifier: Clarify coercion assumptions for unknown argument types (#31690) (Cameron)

Full release notes: [0.164.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01640---2026-12-21)

## [0.163.0] - 2026-12-14

### 🚀 Features

- 53649e2 minifier: Unwrap IIFEs with local declarations (#31329) (Cameron)
- 27887f2 minifier: Inline small functions with control flow at nested direct calls (#31289) (Cameron)
- a0cfc47 minifier: Treat omitted trailing IIFE parameters as `undefined` (#31284) (Cameron)
- 51269c9 minifier: Remove redundant `break` and `continue` in nested statements (#31281) (Cameron)
- 9ea2bbd minifier: Chain consecutive assignments of the same local value (#31277) (Cameron)
- c11cd3d minifier: Chain consecutive assignments of equal primitive values (#31276) (Cameron)
- 8bbb04d minifier: Fold constant `if` conditions with side effects (#31280) (Cameron)
- a0c0f3c minifier: Collapse assignments into member expression bases (#31275) (Cameron)
- 9170137 minifier: Collapse assignments into following local copies (#31269) (Cameron)
- 224bf4d minifier: Collapse assignments into following reads in sequences (#31267) (Cameron)
- 5d30acd minifier: Unwrap standalone IIFEs with simple parameters (#31265) (Cameron)
- 2621d2d minifier: Unwrap standalone IIFEs with control flow (#31264) (Cameron)
- 4689a14 minifier: Inline read-only `var` constants in the same body (#31258) (Cameron)
- 38609a2 minifier: Inline literal IIFE arguments in class expressions (#31255) (Cameron)
- bffc6f0 minifier: Inline single-use function declarations at direct calls in nested functions (#31214) (Cameron)
- 991882c minifier: Reuse stable arguments when unwrapping IIFEs (#31240) (Cameron)
- 684a1bb minifier: Unwrap IIFEs with repeated parameter reads (#31236) (Cameron)
- da99ca3 minifier: Unwrap standalone IIFEs as lexical blocks (#31230) (Cameron)
- c31b9a1 minifier: Inline IIFE arguments at the first evaluated read (#31231) (Cameron)
- e32fee4 minifier: Inline returned IIFE arguments and single-use literals (#31227) (Cameron)
- b4dd3d6 minifier: Unwrap IIFEs with unused parameters (#31225) (Cameron)
- 0072664 minifier: Unwrap parameterless function IIFEs with a single expression or return (#31224) (Cameron)
- 2fb91d7 minifier: Inline single-use function declarations into nested blocks (#31212) (Cameron)
- d0fbc60 minifier: Drop redundant trailing returns before identical return (#31190) (Cameron)
- 365babf minifier: Collapse update expressions into following reads in sequences (#31187) (Cameron)
- ffd57d0 minifier: Fold empty `if` statements in DCE mode (#31176) (Cameron)
- 4e32297 minifier: Inline single-use function declarations in same scope (#31102) (Cameron)
- e28f8f7 ecmascript: Treat built-in static and prototype property reads as side-effect-free (#31104) (Cameron)
- 8e11593 minifier: Classify inline function expressions for pure call folding (#31101) (Cameron)

### 🐛 Bug Fixes

- 54b7a5d minifier: Join uninitialized let declarations after folding assignments (#31325) (Dunqing)
- 92fcaa6 minifier: Inline hoisted var constants after literal property writes (#31317) (Dunqing)
- 0a3f7bc minifier: Avoid partial IIFE argument substitution (#31249) (Cameron)
- 91557de minifier: Fix clippy warning in release builds (#31164) (overlookmotel)
- aca29e9 minifier: Request another pass after in-place peephole rewrites (#30648) (Dunqing)
- 18acad6 codegen: Avoid double-parenthesizing pife function and arrow decorators (#31100) (Cameron)
- ece4d90 minifier: Remove broken operand filter in subtraction folding (#31086) (Cameron)
- 5c715dc ecmascript: Treat object spread with a getter as not a literal value (#30726) (Dunqing)

### ⚡ Performance

- b8ede63 mangler: Reuse frequent initials in two-character binding names (#31271) (Cameron)
- 2029b23 minifier: Skip inlining unused pure IIFE bodies (#31257) (Cameron)
- d97765d minifier: Reuse a sorted `ArenaVec` for function placement scopes (#31256) (Cameron)
- 07f97c7 minifier: Dissolve IIFE scopes as soon as the wrapper is removed (#31250) (Cameron)
- c1ce055 minifier: Reduce redundant fixed-point scans (#25589) (Kotaro Chikuba)
- 338a319 minifier: Remove unused declarations using same-pass reference counts (#31120) (Dunqing)
- d0cdc90 minifier: Update read counts as soon as references are dropped (#30004) (Cameron)
- ced340b minifier: Allocate inline placeholder only when a function is placed (#31107) (Dunqing)

### 📚 Documentation

- 3db9f29 minifier: Add a semantic bookkeeping checklist (#30647) (Dunqing)

Full release notes: [0.163.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01630---2026-12-14)

## [0.162.0] - 2026-12-07

### 💥 BREAKING CHANGES

- 614fe8f compat: [**BREAKING**] Precompute feature bitmasks on `EngineTargets` (#30683) (Cameron)
- 3d81e40 ast: [**BREAKING**] Add `Elision` to `ArrayPattern` elements (#30607) (Yuji Sugiura)
- 5b041eb ast: [**BREAKING**] Add `Elision` to `ArrayAssignmentTarget` elements (#30606) (Yuji Sugiura)

### 🚀 Features

- 023e2e1 minifier: Drop unused inert inline class instantiations (#30911) (Dunqing)
- d1f27a4 minifier: Inline single-use variables past function declarations (#30871) (Cameron)
- ee6af97 parser: Support attributes on ambient modules (#26247) (Cameron)
- b872ffa napi: Expose structured diagnostic codes (#30564) (Boshen)

### 🐛 Bug Fixes

- 64e7c07 codegen: Preserve non-ASCII direct CJS named exports under ascii_only (#30905) (woodfishhhh)
- 15f3179 codegen: Print moved legal JSDoc comments only once (#30727) (Yunfei He)
- c3463a7 codegen: Don't split call arguments for a comment inside the last argument (#30557) (Dunqing)
- bbe1817 codegen: Leave closing braces of generated blocks unmapped (#30713) (Dunqing)
- 6fae3b5 napi/minify: Respect `module: false` and keep the filename's language (#30714) (Dunqing)
- b00c276 minifier,ecmascript: Skip known-method folds that print longer than the call (#30704) (Dunqing)
- 4bd5ea1 codegen: Wrap arrows in a `for` init for JavaScriptCore (#30656) (Dunqing)
- 583c133 minifier: Unescape dynamic template literals (#27940) (limadog9)
- d966992 mangler: Keep names of parameters and `catch` bindings with anonymous function defaults (#27732) (baltasarblanco)
- 55d3b1d minifier: Preserve inferred names in conditional assignments (#27921) (mika)
- 896b7e7 minifier: Keep assignments that name an anonymous function with keepNames (#30299) (baltasarblanco)
- 966fff5 minifier: Remove unused function declarations containing direct eval (#30256) (Lê Văn Xuân Hoàn)
- 0523ec2 minifier: Remove unused calls to functions behind `(0, fn)` (#30602) (Jerry Zhao)
- 36e7337 codegen: Leave synthetic cache conditions unmapped (#30569) (Boshen)
- eb37d7c codegen: Drop annotations that were not applied (#30587) (Dunqing)
- 3ee7b52 minifier: Drop bound console methods (#26568) (akashchamp)

### ⚡ Performance

- 1c0d864 ecmascript: Flatten left-nested string addition chains (#30684) (Cameron)
- fb74db2 codegen: Avoid duplicate precedence lookups in `BinaryExpressionVisitor` (#30801) (Cameron)

### 📚 Documentation

- 3fe0815 agents: Note that codegen output changes need the JS printer updated (#30715) (Dunqing)

Full release notes: [0.162.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01620---2026-12-07)

## [0.161.0] - 2026-11-30

### 💥 BREAKING CHANGES

- b7dd935 ast: [**BREAKING**] Split object methods into `ObjectMethodProperty` (#29951) (Cameron)

### 🚀 Features

- 558f4aa minifier: Collapse `x = e; return x` into `return x = e` (#30504) (Cameron)

### 🐛 Bug Fixes

- 3d6adc0 minifier: Keep spread objects whose methods use super (#30521) (Ilakian Puvanendra)
- c7d3f6b napi/minify, napi/transform: Do not produce codeframe for options errors (#30431) (overlookmotel)
- a0c41dd mangler: Keep CommonJS wrapper names on top-level bindings (#27975) (Cestercian)
- 4b63792 napi: Type source map `sources` as `Array<string | null>` (#30344) (Cameron)
- cb9636b parser: Reject unnamed generic and ambient TypeScript function declarations (#30285) (Cameron)
- ad66bdb parser: Reject decorator calls after parenthesized and non-member expressions (#30213) (Dunqing)
- 8f42fa2 codegen: Map a call with a generated callee at the call's span (#30204) (Dunqing)
- 4675362 minifier: Keep `(0, fn)` in NamedEvaluation positions with keepNames (#30052) (Dunqing)
- 9162a8e codegen,packages/codegen: Parenthesize conditional `infer` constraints (#30101) (Cameron)
- 78659f6 minifier: Keep indirect access in decorator expressions (#30086) (oxc-captain[bot])
- f00f85b minifier: Keep decorated private class members (#30094) (oxc-captain[bot])
- e8923b9 codegen,packages/codegen: Parenthesize `asserts` type references before keywords (#30091) (Cameron)
- aaa89af codegen: Stabilize minified spacing before TypeScript unions and intersections (#30087) (Cameron)
- ad63be4 codegen,packages/codegen: Parenthesize decorators not of the form `@a.b` or `@a.b()` (#30083) (Cameron)

### ⚡ Performance

- d3e39c5 napi: Drop all data on worker thread (#30434) (overlookmotel)

### 📚 Documentation

- e18e0b3 napi: Improve JSDoc comments for all NAPI entry point functions (#30437) (overlookmotel)
- 91608e6 minifier: Clarify input requirements and parenthesis handling (#30089) (Cameron)

Full release notes: [0.161.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01610---2026-11-30)

## [0.160.0] - 2026-11-23

### 💥 BREAKING CHANGES

- b90b3aa ast: [**BREAKING**] Remove `base` field from `NumericLiteral` and `BigIntLiteral` (#29919) (overlookmotel)

### 🚀 Features

- 2384875 minifier: Remove redundant `| 0` under bitwise operators (#29991) (Cameron)
- abf889f minifier: Flatten nested string concatenations (#30015) (Cameron)
- 5f51bd3 minifier: Fold division with short numeric results (#29994) (Cameron)
- 1102f24 minifier: Flatten nested untagged template literals (#29993) (Cameron)
- 12897a0 minifier: Fold switch with one case and default into if-else (#29990) (Cameron)
- f9e90de minifier: Fold numeric identities like `x - 0` and `x * 1` (#29926) (Dunqing)
- c265eda minifier,ecmascript: Fold additive zero and safe offsets on int32/uint32 expressions (#29865) (Andre_Ramirez)

### 🐛 Bug Fixes

- d615de4 codegen: Parenthesize TypeScript instantiation expressions used as operands (#30065) (Cameron)
- 90b5af9 codegen: Keep `()` on minified `new` expressions with type arguments (#30062) (Cameron)
- adf284e mangler: Use debug names for private members (#30061) (Cameron)
- 7fa5d50 codegen: Keep comments from ending a line after code (#29814) (Yuji Sugiura)
- 41dbc08 mangler: Keep names set by redeclarations with keepNames (#30055) (Dunqing)
- 8488767 codegen: Parenthesize private `in` tests in `for` initializers (#30037) (Cameron)
- e9e80b1 codegen: Parenthesize for-of heads that print a leading `let` or `async` (#30025) (Cameron)
- a54befb codegen: Avoid double parentheses around `as`/`satisfies` for-of heads (#30024) (Cameron)
- 157673a codegen: Parenthesize comma expressions in export assignments (#30022) (Cameron)
- bedf3f5 codegen: Parenthesize comma expressions in enum initializers (#30021) (Cameron)
- 11bafb6 codegen: Parenthesize comma expressions in JSX containers (#30020) (Cameron)
- 967a97c codegen: Print a computed key for renamed `__proto__` shorthand (#30019) (Cameron)
- 64b7176 minifier: Preserve throwing `String.fromCodePoint` calls (#30014) (Cameron)
- f17a216 ecmascript: Evaluate unary expressions in `ToNumber` (#30009) (Cameron)
- 181dd40 ecmascript: Canonicalize RegExp flags in string conversion (#30008) (Cameron)
- cf35a2e ecmascript: Respect shadowed `NaN` in strict equality (#30005) (Cameron)
- 2d9246e minifier: Don't inline block-level vars visible to an outer direct eval (#29992) (Cameron)
- 32798b3 minifier: Don't treat reassigned `@__NO_SIDE_EFFECTS__` functions as pure (#29974) (oxc-captain[bot])
- c589002 minifier: Drop redeclarations of removed declarations (#29415) (Dunqing)
- 2f6a11f semantic: Keep catch parameters in the catch clause scope (#29635) (Dunqing)
- 60718a1 minifier: Keep unused classes with a static computed `prototype` key (#27966) (baltasarblanco)
- b7e2beb minifier: Preserve indirect calls when inlining eval aliases (#29725) (Yunfei He)

### ⚡ Performance

- 209f078 mangler: Include digits in trailing character frequency order (#29437) (camc314)
- 892f086 various: Avoid copying source text in `OxcDiagnostic::render_with_source_code` callers (#29850) (overlookmotel)
- 7c39be0 minifier: Avoid rebuilding variable declarations when keeping all declarators (#29767) (camc314)

### 📚 Documentation

- 158fcf5 minifier: Fix duplicated word in comment (#30059) (Dunqing)
- 3ff249b skills: Share PR title guidance with triagebot (#29980) (Cameron)
- 1da6ea8 skills: Merge PR guidance into pr-guide skill (#29866) (Dunqing)
- 9740083 minifier: Clarify when variable declarations are merged (#29768) (camc314)

Full release notes: [0.160.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01600---2026-11-23)

## [0.159.0] - 2026-11-16

### 🚀 Features

- 63b8158 minifier: Inline single use function declaration to assignment (#28917) (Aadharsh  Pannirselvam)
- eb1833e mangler: Mangle labels (#29614) (camc314)
- ccca379 minifier: Remove unused labels (#29607) (camc314)

### 🐛 Bug Fixes

- 1dc0ee9 semantic: Preserve catch and var binding identities (#28739) (Dunqing)

## [0.158.0] - 2026-11-09

### 🐛 Bug Fixes

- 7243594 minifier: Preserve throwing ArrayBuffer and URI calls (#29012) (camc314)

### 📚 Documentation

- 157fc5a napi/minify: Correct minifier capabilities and caveats (#29064) (camc314)

## [0.156.0] - 2026-10-27

### 💥 BREAKING CHANGES

- cf8296f ecmascript: [**BREAKING**] Fold surrogate strings with JSStr constants (#27098) (Dunqing)

## [0.154.0] - 2026-10-13

### 🐛 Bug Fixes

- 1e4c6ee minifier: Preserve parameter writes through mapped arguments (#27494) (Dunqing)

## [0.152.0] - 2026-09-28

### 🚀 Features

- f585cb4 napi: Add threadless WASI builds (#26898) (Boshen)

## [0.150.0] - 2026-09-14

### 🚀 Features

- 9ef028c codegen: Add `ascii_only` option (#25994) (Samuel Attard)

## [0.149.0] - 2026-09-07

### 🐛 Bug Fixes

- affeb14 minifier: Mangle class private members in Node API (#26118) (碳苯 Carbon)

## [0.145.0] - 2026-08-18

### 🚀 Features

- a169e4a napi/minify: Expose property name mangling options (#24741) (Dunqing)
- 2f5cdb1 minifier: Add property name mangling (#24740) (Dunqing)

### 🐛 Bug Fixes

- 241c559 napi/minify: Accept RegExp for property filters (#25827) (Dunqing)
- db44651 napi: Disable reuseWorker in browser bindings (#25640) (leaysgur)

## [0.139.0] - 2026-07-06

### 🚀 Features

- 4eb074e mangler: Add `reserved` option for names that must not be mangled (#24041) (Dunqing)

## [0.135.0] - 2026-06-08

### 📚 Documentation

- 275d318 napi/minifier: Point `target` to oxc docs (#23102) (camc314)

## [0.133.0] - 2026-05-26

### 🚀 Features

- e857b0c napi/minify: Expose legalComments option and result (#20370) (Boshen)

## [0.128.0] - 2026-04-27

### 🛡️ Security

- d8076c9 deps: Update rolldown (#21639) (renovate)

## [0.125.0] - 2026-04-13

### 🚀 Features

- f134e24 minifier: Support `property_write_side_effects` option to drop unused property assignments (#20773) (Dunqing)

## [0.119.0] - 2026-03-14

### 🚀 Features

- e7163b6 ecmascript: Add known-globals to side-effect-free property reads (#20212) (Dunqing)

## [0.117.0] - 2026-03-09

### 🐛 Bug Fixes

- ee0491e apps,napi: Explicitly specify libs in tsconfigs (#20071) (camc314)

### ⚡ Performance

- 2baa5fb napi: Unify build-test profile to coverage for cache sharing (#20090) (Boshen)

## [0.113.0] - 2026-02-10

### 💥 BREAKING CHANGES

- 2bf7293 mangler: [**BREAKING**] Enable `top_level` by default for modules and commonjs (#18278) (sapphi-red)

### 🐛 Bug Fixes

- 487601b napi: Disable mimalloc on Windows to fix worker_threads crash (#18923) (Boshen)

## [0.111.0] - 2026-01-26

### 💥 BREAKING CHANGES

- af0ca46 span: [**BREAKING**] Use `ModuleKind::CommonJS` for `SourceType::cjs()` (#18276) (sapphi-red)

### 📚 Documentation

- 8ccd853 npm: Update package homepage URLs and add keywords (#18509) (Boshen)

## [0.106.0] - 2025-12-29

### 🚀 Features

- e031056 codegen: Add `sourcemap` feature flag (#17305) (Boshen)
- 8e4409a minifier: Add `invalid_import_side_effects` option (#17300) (sapphi-red)

## [0.102.0] - 2025-12-08

### 💥 BREAKING CHANGES

- 083fea9 napi/parser: [**BREAKING**] Represent empty optional fields on JS side as `null` (#16411) (overlookmotel)

## [0.100.0] - 2025-12-01

### 💥 BREAKING CHANGES

- 934d873 napi: [**BREAKING**] Drop `armv7-unknown-linux-musleabihf` support (#16105) (Boshen)

## [0.98.0] - 2025-11-17

### 💥 BREAKING CHANGES

- ea51b0b napi: [**BREAKING**] Standardize function naming with sync suffixes (#15661) (Boshen)

### 🚀 Features

- f5ce55a napi: Export all options using wildcard exports (Boshen)

## [0.97.0] - 2025-11-11

### 🚀 Features

- 1c31cb1 napi/minify: Expose `treeshake` options (#15109) (copilot-swe-agent)

### 📚 Documentation

- 3dc24b5 linter,minifier: Always refer as "ES Modules" instead of "ES6 Modules" (#15409) (sapphi-red)

## [0.96.0] - 2025-10-30

### 🚀 Features

- 9e36186 napi/minify: Expose `drop_labels` option (#14635) (sapphi-red)
- d09c7ee minifier: Add `drop_labels` feature (#14634) (sapphi-red)


## [0.95.0] - 2025-10-15

### 🚀 Features

- c19c9ec napi/minify: Expose join_vars, sequences, and max_iterations options (#14545) (IWANABETHATGUY)

### 🐛 Bug Fixes

- 32a41cf napi/minify: S/passes/max_iterations to avoid confusion (#14608) (Boshen)
- 14686a4 napi/minify: Handle boolean values for `compress.unused` option (#14513) (Kentaro Suzuki)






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

### 💥 BREAKING CHANGES

- 6fcb0d0 minifier: [**BREAKING**] Receive supported engines instead of ecmascript versions (#13933) (sapphi-red)

### 🐛 Bug Fixes

- 21bbf95 napi: Rebuild bindings file for NAPI packages (#13889) (overlookmotel)

### 💼 Other

- fb347da crates: V0.91.0 (#13961) (Boshen)


## [0.91.0] - 2025-09-22

### 💥 BREAKING CHANGES

- 6fcb0d0 minifier: [**BREAKING**] Receive supported engines instead of ecmascript versions (#13933) (sapphi-red)

### 🐛 Bug Fixes

- 21bbf95 napi: Rebuild bindings file for NAPI packages (#13889) (overlookmotel)

### 💼 Other

- fb347da crates: V0.91.0 (#13961) (Boshen)


## [0.91.0] - 2025-09-21

### 💥 BREAKING CHANGES

- 6fcb0d0 minifier: [**BREAKING**] Receive supported engines instead of ecmascript versions (#13933) (sapphi-red)

### 🐛 Bug Fixes

- 21bbf95 napi: Rebuild bindings file for NAPI packages (#13889) (overlookmotel)


## [0.91.0] - 2025-09-21

### 💥 BREAKING CHANGES

- 6fcb0d0 minifier: [**BREAKING**] Receive supported engines instead of ecmascript versions (#13933) (sapphi-red)

### 🐛 Bug Fixes

- 21bbf95 napi: Rebuild bindings file for NAPI packages (#13889) (overlookmotel)


## [0.90.0] - 2025-09-18

### 🚀 Features

- b52389a node: Bump `engines` field to require Node.js 20.19.0+ for ESM support (#13879) (Copilot)

### 🐛 Bug Fixes

- 9796ec1 napi: Fix binding files (Boshen)


## [0.90.0] - 2025-09-18

### 🚀 Features

- b52389a node: Bump `engines` field to require Node.js 20.19.0+ for ESM support (#13879) (Copilot)

### 🐛 Bug Fixes

- 9796ec1 napi: Fix binding files (Boshen)














## [0.83.0] - 2025-08-29

### 💥 BREAKING CHANGES

- 34d0a01 napi/minify,transform: [**BREAKING**] Change module type to ESM (#13349) (Boshen)

### 🚀 Features

- 593f54c minifier: Add `--max-iterations` for debugging (#13291) (sapphi-red)
- a0e0a91 oxc_minify_napi: Expose `CodeGenOptions` (#13288) (sapphi-red)


## [0.83.0] - 2025-08-29

### 💥 BREAKING CHANGES

- 34d0a01 napi/minify,transform: [**BREAKING**] Change module type to ESM (#13349) (Boshen)

### 🚀 Features

- 593f54c minifier: Add `--max-iterations` for debugging (#13291) (sapphi-red)
- a0e0a91 oxc_minify_napi: Expose `CodeGenOptions` (#13288) (sapphi-red)


## [0.82.3] - 2025-08-20

### 🐛 Bug Fixes

- f10ac33 codegen: Remove end sourcemaps for `}`, `]`, `)` (#13180) (Boshen)


## [0.82.3] - 2025-08-20

### 🐛 Bug Fixes

- f10ac33 codegen: Remove end sourcemaps for `}`, `]`, `)` (#13180) (Boshen)


## [0.82.2] - 2025-08-17

### 🚜 Refactor

- 5223562 codegen: Adjust some source mappings (#13084) (Boshen)


## [0.82.2] - 2025-08-17

### 🚜 Refactor

- 5223562 codegen: Adjust some source mappings (#13084) (Boshen)


## [0.82.1] - 2025-08-13

### 🚀 Features

- 993db89 minifier: `.minify` and `.dce` methods; run dce in loop (#13026) (Boshen)


## [0.82.1] - 2025-08-13

### 🚀 Features

- 993db89 minifier: `.minify` and `.dce` methods; run dce in loop (#13026) (Boshen)






## [0.80.0] - 2025-08-03

### 🚀 Features

- 2093f65 napi/minify: Make `MinifyOptions` pub (#12753) (Boshen)

### 🧪 Testing

- 0ec214b napi: Compile tests in debug mode (#12750) (overlookmotel)


## [0.80.0] - 2025-08-03

### 🚀 Features

- 2093f65 napi/minify: Make `MinifyOptions` pub (#12753) (Boshen)

### 🧪 Testing

- 0ec214b napi: Compile tests in debug mode (#12750) (overlookmotel)


## [0.79.1] - 2025-07-31

### 🚀 Features

- a286dd4 minifier: Remove unnecessary 'use strict' directive (#12642) (Boshen)
- 75cf797 napi/minify: Publish crate (#12611) (Boshen)


## [0.79.1] - 2025-07-31

### 🚀 Features

- a286dd4 minifier: Remove unnecessary 'use strict' directive (#12642) (Boshen)
- 75cf797 napi/minify: Publish crate (#12611) (Boshen)



## [0.78.0] - 2025-07-24

### 🚜 Refactor

- 1cf08c0 minifier: Make DCE remove more code to align with rollup (#12427) (Boshen)


## [0.77.3] - 2025-07-20

### ⚡ Performance

- 8bae417 codegen: Remove the useless tokens generated by some expressions (#12394) (Boshen)



## [0.77.1] - 2025-07-16

### 🚀 Features

- 1b80633 minifier: Remove unused function declaration (#12318) (Boshen)
- 3f33e8c minifier: Remove unused assignment expression (#12314) (Boshen)
- fb8289c minifier: Remove unused variable declaration (#11796) (Boshen)

### 🐛 Bug Fixes

- cd98426 semantic: Handle var hoisting in catch block with same catch parameter name (#12313) (Dunqing)


## [0.77.0] - 2025-07-12

### 🚜 Refactor

- baa3726 tests/napi: Add `build-test` script for tests (#12132) (camc314)


## [0.76.0] - 2025-07-08

### 🚀 Features

- 395aa5e napi/minify: Return parse errors (#12112) (Boshen)




## [0.74.0] - 2025-06-23

### 💥 BREAKING CHANGES

- 7a05e71 minifier: [**BREAKING**] Add `Treeshake` options (#11786) (Boshen)



## [0.73.1] - 2025-06-17

### 🚀 Features

- 81ef443 napi: Add `aarch64-linux-android` target (#11769) (LongYinan)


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

## [0.71.0] - 2025-05-20

### Features

- d67c9e5 napi: Bump napi to beta (#11159) (Boshen)

### Bug Fixes

- 963167d napi: Fix cfg feature on global_allocator (Boshen)

## [0.70.0] - 2025-05-15

### Features

- 647b6f3 napi: Add arm musl (#10958) (Bernd Storath)

### Bug Fixes

- 584d8b9 napi: Enable mimalloc `no_opt_arch` feature on linux aarch64 (#11053) (Boshen)

## [0.69.0] - 2025-05-09

### Features

- 22ba60b napi: Add `s390x-unknown-linux-gnu` build (#10892) (Boshen)
- 308fe73 napi: Add `x86_64-unknown-freebsd` and `riscv64gc-unknown-linux-gnu` builds (#10886) (Boshen)

## [0.68.1] - 2025-05-04

### Bug Fixes

- bd953fc napi/minify: Need to remove all comments (#10785) (Boshen)

## [0.68.0] - 2025-05-03

### Features

- b01cb45 codegen: A way to keep legal comments after minification (#10689) (Boshen)

## [0.61.2] - 2025-03-23

### Features

- ea3de06 mangler: Support `keep_names` option (#9898) (sapphi-red)

## [0.61.0] - 2025-03-20

### Features

- dcd356e minifier: Support `keep_names` option (#9867) (sapphi-red)
- 6565fc4 napi: Feature gate allocator (#9921) (Boshen)

### Testing

- e637e2e napi/parser: Tweak vitest config (#9878) (Hiroshi Ogawa)

## [0.60.0] - 2025-03-18

### Features

- aa3dff8 napi: Add mimalloc to parser and transformr (#9859) (Boshen)

### Refactor

- 7106e5d napi: Disable unused browser fs (#9848) (hi-ogawa)

## [0.59.0] - 2025-03-18

### Performance

- 84fa538 minify: Use mimalloc-safe to replace mimalloc (#9810) (LongYinan)

## [0.58.0] - 2025-03-13

### Documentation

- a6c9b09 napi/minifier: Improve documentation (#9736) (Boshen)

## [0.57.0] - 2025-03-11

- ef6e0cc semantic: [**BREAKING**] Combine `SymbolTable` and `ScopeTree` into `Scoping` (#9615) (Boshen)

### Refactor

- c6edafe napi: Remove `npm/oxc-*/` npm packages (#9631) (Boshen)

