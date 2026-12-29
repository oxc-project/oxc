# Changelog

All notable changes to this package will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0).

## [0.165.1] - 2026-12-28

No significant changes.

Full release notes: [0.165.1](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01651---2026-12-28)

## [0.165.0] - 2026-12-28

No significant changes.

Full release notes: [0.165.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01650---2026-12-28)

## [0.164.0] - 2026-12-21

### 💥 BREAKING CHANGES

- 9bb753c allocator: [**BREAKING**] Size AST clones up front, sharing the source text (#30686) (Jerry Zhao)

### 🚀 Features

- 2788916 allocator: Implement `CloneIn` for tuples (#31590) (overlookmotel)
- 53675d7 allocator: Add `Allocator::used_ranges` method (#31456) (overlookmotel)
- e4bc240 allocator: Fixed-size allocators never allocate at very start of block (#31445) (overlookmotel)
- 560afe3 parser: Align `Source`'s contents on 64 (#31369) (overlookmotel)

### ⚡ Performance

- cd7728a allocator: Vectorize ArenaVec extension from owned iterators (#31672) (Cameron)

Full release notes: [0.164.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01640---2026-12-21)

## [0.163.0] - 2026-12-14

### 💥 BREAKING CHANGES

- 147b401 allocator: [**BREAKING**] Release fixed-size blocks in `Arena`'s drop (#31074) (overlookmotel)
- c42ebcc allocator: [**BREAKING**] Remove `Allocator::from_raw_parts` and `from_raw_parts` Cargo feature (#30949) (overlookmotel)
- 4b44d21 allocator: [**BREAKING**] Move `Allocator::set_cursor_ptr` behind `fixed_size` Cargo feature (#30947) (overlookmotel)

### 🚀 Features

- 6f8e8f6 allocator: Implement `CloneIn` for `ArenaHashSet` (#31251) (overlookmotel)
- b963584 allocator, napi/parser, oxlint/plugins: Fixed-size allocators use `mmap` on Linux (#31150) (overlookmotel)
- 6905d3e allocator: Add `Allocator::from_fixed_size_block` method (#30890) (overlookmotel)

### 🐛 Bug Fixes

- d5d6a69 linter/plugins: Create buffers for JS plugins without NAPI-RS `Uint8Array` (#31168) (overlookmotel)
- 3f65628 allocator: Fix clippy warnings on 32-bit and big-endian systems (#31155) (overlookmotel)
- 3648ea7 napi/parser, linter/plugins: Create raw transfer buffers on Rust side (#30892) (overlookmotel)

### ⚡ Performance

- b72bec4 napi/parser, linter/plugins: Fast path for deserializing strings in ASCII head and tail of source text (#31301) (overlookmotel)
- 2b98053 napi/parser, linter/plugins: Avoid searching source for first non-ASCII byte on JS side (#31300) (overlookmotel)

### 📚 Documentation

- 629d289 allocator: Clarify wording around freeing memory in fixed-size allocator comments (#31145) (overlookmotel)
- 69d7524 allocator: Document methods of `VirtualMemory` implementation for Miri (#31144) (overlookmotel)
- f260e1b allocator: Clarify comments in fixed-size allocators implementation (#31143) (overlookmotel)
- 29ae7d5 allocator: Fix outdated comments (#30898) (overlookmotel)

Full release notes: [0.163.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01630---2026-12-14)

## [0.162.0] - 2026-12-07

### 🚀 Features

- 91573cb data_structures: Use `MaybeUninit` and borrowed backing in `BufferedVec` (#30679) (Cameron)

### ⚡ Performance

- 372cc02 allocator: Hoist locals in `Vec::extend_desugared` and specialize `extend_from_slice` / `Extend<&T>` (#30827) (Cameron)
- 38dd119 allocator/bitset: Iterate `BitSet::ones` word-at-a-time (#30825) (Cameron)
- 6c55fb8 napi/parser, linter/plugins: Raw transfer create `Source` from source text in buffer without copying (#30706) (overlookmotel)

### 📚 Documentation

- dd3ecaf allocator: Update docs for `Source` instead of `Parser` (#29960) (overlookmotel)

Full release notes: [0.162.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01620---2026-12-07)

## [0.161.0] - 2026-11-30

### 🚀 Features

- 45c9e9a allocator: Allow arena chunks to come from a parent allocator (#29903) (YT)

### 🐛 Bug Fixes

- 875da63 parser: Discard dynamic imports and `import.meta`s recorded by a rewound parse (#30507) (Cameron)

### 📚 Documentation

- e6e00d6 allocator: Clarify comments about parent allocators (#30360) (overlookmotel)

Full release notes: [0.161.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01610---2026-11-30)

## [0.160.0] - 2026-11-23

### 🐛 Bug Fixes

- 4fb4887 allocator: Require Sync allocator for Drain Send (#26152) (Cameron)

Full release notes: [0.160.0](https://github.com/oxc-project/oxc/blob/main/crates/CHANGELOG.md#01600---2026-11-23)

## [0.159.0] - 2026-11-16

### 🚀 Features

- bfe9a81 data_structures: Add buffered vector batch reservations (#29365) (Boshen)

## [0.158.0] - 2026-11-09

### 📚 Documentation

- 261c4a2 allocator: Clarify arena storage and memory reclamation (#29066) (camc314)

## [0.149.0] - 2026-09-07

### 🚀 Features

- 32bdc5b allocator: Construct `ArenaHashSet` with any `Default` hasher (#26372) (Dunqing)

### 🐛 Bug Fixes

- 00dea7a allocator: Gate `Allocator::data_end_ptr` behind fixed_size feature (#26248) (camc314)

## [0.148.0] - 2026-08-31

### 💥 BREAKING CHANGES

- a31567a allocator: [**BREAKING**] Make `Allocator::cursor_ptr` and `data_end_ptr` private (#26081) (overlookmotel)

## [0.147.0] - 2026-08-24

### 🐛 Bug Fixes

- 2cde1f6 rust: Address nightly deprecations (#25998) (Boshen)

## [0.144.0] - 2026-08-10

### 🚀 Features

- b3c1b30 allocator: Add `ArenaVec::push_mut` (#25338) (overlookmotel)

### 📚 Documentation

- fe111eb allocator: Improve doc comments for `Arena` methods (#24922) (overlookmotel)

## [0.143.0] - 2026-08-03

### 💥 BREAKING CHANGES

- f0a41c8 allocator: [**BREAKING**] Remove `ArenaBox::dangling` method (#25236) (overlookmotel)

### 🚀 Features

- 3c8312e allocator: Make `Box` `Send` + `Sync` when the type it contains is (#25242) (overlookmotel)

## [0.141.0] - 2026-07-20

### 🚀 Features

- f08b152 allocator: Implement `FromIn` for array to `Vec` conversion (#24620) (overlookmotel)
- 2338c13 track-memory-allocations: Track heap deallocs, alloc bytes, and peak growth (#24619) (Boshen)

### 🐛 Bug Fixes

- 40c2f43 allocator: `Vec::from_array_in` do not allocate zero-length array (#24628) (overlookmotel)

### ⚡ Performance

- c35d8ab allocator: Mark `ReplaceWith` panic path cold (#24515) (camc314)
- ba65790 semantic, allocator: Branchless `clone_in` for semantic IDs (#24564) (overlookmotel)

## [0.140.0] - 2026-07-13

### 🐛 Bug Fixes

- 460176a track-memory-allocations: Exclude arena chunks from Sys allocs (#24292) (Dunqing)

### ⚡ Performance

- 3ff0234 allocator: Remove `unwrap` from `ReplaceWith` (#24365) (overlookmotel)

## [0.139.0] - 2026-07-06

### 🚀 Features

- 7db7a29 allocator: Add `ReplaceWith` trait (#24012) (overlookmotel)

### 📚 Documentation

- 30d17f5 allocator: Clarify docs for `TakeIn::take_in_box` (#24093) (overlookmotel)

## [0.138.0] - 2026-06-29

### 💥 BREAKING CHANGES

- 36009dd allocator: [**BREAKING**] `GetAllocator::allocator` take `&self` (#23676) (overlookmotel)
- bd74f9d allocator: [**BREAKING**] Rename `AllocatorAccessor` trait to `GetAllocator` (#23675) (overlookmotel)

### 🚀 Features

- fcbf993 allocator: Add `Vec::from_value_in` method (#23718) (overlookmotel)
- 989ddb7 allocator: Add `Vec::from_box_in` method (#23717) (overlookmotel)
- 9d1aa7f allocator: Improve `PartialEq` for `Vec` (#23716) (overlookmotel)

### 🐛 Bug Fixes

- 0b3021f allocator: Remove `Vec::from_box_in` (#23873) (overlookmotel)
- 7231d55 allocator: Fix unsound lifetime extension in `Box::new_in` (#23685) (overlookmotel)

## [0.137.0] - 2026-06-18

### 💥 BREAKING CHANGES

- 7a76cd3 estree: [**BREAKING**] Make whether to include TS fields a runtime option (#23574) (overlookmotel)

### ⚡ Performance

- bcb3894 minifier: Incremental scoping refresh, delete LiveUsageCollector (#23197) (Dunqing)

## [0.136.0] - 2026-06-15

### 📚 Documentation

- 65b6d7a allocator: Fix memory leaks in `Arena` examples (#23257) (overlookmotel)

## [0.131.0] - 2026-05-15

### 🐛 Bug Fixes

- 4ab57eb allocator: Fixed-size allocators use `VirtualAlloc` on Windows (#22124) (overlookmotel)
- 66d77eb allocator: Fix segfault on Linux MUSL with fixed-size allocators (#22388) (overlookmotel)

### ⚡ Performance

- 73a9043 allocator/bitset: Avoid temp heap `String` allocation (#22403) (camc314)

## [0.129.0] - 2026-05-05

### 💥 BREAKING CHANGES

- 0ffbe0d allocator: [**BREAKING**] Remove `Allocator::end_ptr` method (#21871) (overlookmotel)

### ⚡ Performance

- 0bf0cb9 allocator: Per-platform `Arena::new_fixed_size` implementations (#22088) (overlookmotel)

### 📚 Documentation

- 62ec410 allocator: Correct doc comment for `Allocator::from_raw_parts` (#22093) (overlookmotel)
- 3e152c6 allocator: Correct typos in comments (#22092) (overlookmotel)
- e220855 allocator: Correct doc comment for `Allocator::set_cursor_ptr` (#21866) (overlookmotel)

## [0.128.0] - 2026-04-27

### 🚀 Features

- b738a39 allocator: Add `Allocator::cursor_ptr` method (#21773) (overlookmotel)

### 🐛 Bug Fixes

- 674dfac allocator: `Arena` retry allocation when chunk size approaches maximum (#21777) (overlookmotel)
- f130cc0 allocator: Fix arithmetic overflow in `Arena::new_chunk_memory_details` (#21745) (overlookmotel)
- b9bf239 allocator: Fix UB in `Arena::grow_zeroed` (#21739) (overlookmotel)
- d2b9389 allocator: Clippy warning when building without `testing` feature (#21681) (camc314)

### ⚡ Performance

- 0044392 allocator: Reduce branches when allocating new chunk (#21776) (overlookmotel)
- 7896bd0 allocator: `Allocator::used_bytes` do not use chunk iterator (#21771) (overlookmotel)
- a5c562f allocator: Remove check in `Arena::new_chunk_memory_details` (#21750) (overlookmotel)
- 35bbe1f allocator: `Arena` use unchecked size round up where guaranteed no overflow (#21743) (overlookmotel)
- ffe229b allocator: Remove unnecessary check from `Arena::try_alloc_layout_slow_impl` (#21732) (overlookmotel)
- 72fece5 allocator: Use `NonNull::offset_from_unsigned` in `Arena::chunk_capacity` (#21731) (overlookmotel)
- 1b58029 allocator: Move code into cold path in `Arena::alloc_layout` (#21622) (overlookmotel)
- 3cf7cef allocator: Reduce instructions on allocation hot path (#21510) (overlookmotel)

### 📚 Documentation

- 93b7dbd allocator: Improve doc comments for `ChunkFooter` (#21733) (overlookmotel)

## [0.127.0] - 2026-04-20

### ⚡ Performance

- be2b392 allocator: Store pointers directly in `Arena` (#21483) (overlookmotel)

## [0.126.0] - 2026-04-15

### 💥 BREAKING CHANGES

- 24fb7eb allocator: [**BREAKING**] Rename `Box` and `Vec` methods (#21395) (overlookmotel)

### 📚 Documentation

- c5b19bb allocator: Reformat comments in `Arena` (#21448) (overlookmotel)
- 922cbee allocator: Remove references to "bump" from comments (#21397) (overlookmotel)

## [0.125.0] - 2026-04-13

### 🐛 Bug Fixes

- b43250a allocator: Move allocation tracking into `Bump` (#21342) (overlookmotel)
- 36f505f allocator: `StringBuilder` use `Allocator::alloc_layout` (#21340) (overlookmotel)
- 7a08a6f allocator: Fix allocation counting in `Allocator::alloc_concat_strs_array` (#21336) (overlookmotel)
- bd8bd39 allocator: Remove unsafe hacks from `from_raw_parts` methods (#21283) (overlookmotel)
- 8f4c340 allocator: Remove dangerous pointer const to mut cast (#21279) (overlookmotel)

### ⚡ Performance

- c3ca6f6 allocator: `StringBuilder::from_strs_array_in` check for 0 length earlier (#21338) (overlookmotel)
- c2422bb allocator: `Allocator::alloc_concat_strs_array` check for 0 length earlier (#21337) (overlookmotel)
- 04b0fdc allocator: Mark `Allocator::alloc_layout` as `#[inline(always)]` (#21335) (overlookmotel)
- 17aee9e allocator: Use `offset_from_unsigned` in `ChunkFooter::as_raw_parts` (#21280) (overlookmotel)

### 📚 Documentation

- f5e1845 allocator: Upgrade headers in doc comments for `Bump` (#21263) (overlookmotel)
- 2870174 allocator: Upper case `SAFETY` in comments (#21253) (overlookmotel)
- dd47359 allocator: Add doc comments for panics and errors (#21230) (overlookmotel)

## [0.124.0] - 2026-04-06

### 🐛 Bug Fixes

- fc7f60c allocator: Revert changes to `get_current_chunk_footer_field_offset` (#20964) (overlookmotel)

### ⚡ Performance

- 91cf105 allocator: Increase initial chunk size from 512B to 16KB (#20968) (overlookmotel)
- cbc0c21 allocator: Add `#[cold]` to to error handling functions (#20967) (overlookmotel)

### 📚 Documentation

- f5e228f allocator: Fix typo in comment (#20972) (overlookmotel)
- 7159d51 allocator: Improve doc comment examples for `vec2::Vec` (#20969) (overlookmotel)
- b1da750 allocator, data_structures: Correct comments (#20966) (overlookmotel)

## [0.123.0] - 2026-03-30

### ⚡ Performance

- 89a5374 allocator: Remove op from `StringBuilder::grow_one` (#20650) (overlookmotel)

## [0.117.0] - 2026-03-09

### 🚀 Features

- 8345318 allocator: Add methods for boxed slices `ArenaBox<[T]>` (#19968) (overlookmotel)
- f83be30 allocator: Add `Vec::push_fast` method (#19959) (overlookmotel)

## [0.116.0] - 2026-03-02

### 🚀 Features

- c2a42f6 allocator: Add `Vec::into_bump_slice_mut` (#19895) (overlookmotel)

## [0.114.0] - 2026-02-16

### ⚡ Performance

- aa1e1a8 allocator: Inline BitSet accessors (#19331) (Boshen)

### 📚 Documentation

- 569aa61 rust: Add missing rustdocs and remove missing_docs lint attrs (#19306) (Boshen)

## [0.113.0] - 2026-02-10

### 🚀 Features

- e316857 allocator/bitset: Add `Ones` iterator to `BitSet` (#19027) (sapphi-red)

### ⚡ Performance

- ed8c054 oxc_str: Add precomputed hash to Ident for fast HashMap lookups (#19143) (Boshen)

## [0.112.0] - 2026-02-02

### 💥 BREAKING CHANGES

- 445cb1a oxc_allocator: [**BREAKING**] Remove dangerous `Allocator` methods (#18715) (overlookmotel)

## [0.111.0] - 2026-01-26

### ⚡ Performance

- 2349031 allocator: Increase initial chunk size from 512B to 16KB (#18234) (Boshen)

## [0.109.0] - 2026-01-19

### ⚡ Performance

- 46cd73d allocator: Add #[cold] annotations to error handling functions (#18181) (Boshen)
- 8da684e allocator: Type-erase RawVec::finish_grow inner function (#18175) (Boshen)

## [0.106.0] - 2025-12-29

### 🚀 Features

- 5f963dd allocator/bitset: Add `clear` method to reset all bits (#17380) (camc314)

## [0.105.0] - 2025-12-22

### 🐛 Bug Fixes

- adb41ba allocator: `AllocatorPool` do not consume all memory on Windows (#17094) (overlookmotel)
- b87600a allocator: Fix potential deadlock in `FixedSizeAllocatorPool` (#17112) (overlookmotel)

### ⚡ Performance

- cee4a6c allocator: Use `Stack` in `AllocatorPool`s (#17136) (overlookmotel)

## [0.104.0] - 2025-12-19

### 🚀 Features

- d209c21 allocator: Add cap to FixedSizeAllocatorPool and block when exhausted (#17023) (Cameron)
- fb2af91 allocator: Add bitset utils (#17042) (zhaoting zhou)

### 🐛 Bug Fixes

- fb9e193 linter: OOM problems with custom plugins (#17082) (overlookmotel)

### ⚡ Performance

- b657bb6 allocator: Reduce time `Mutex` lock is held in `FixedSizeAllocatorPool::get` (#17079) (overlookmotel)

## [0.99.0] - 2025-11-24

### 🚀 Features

- 102365d allocator/vec: Add `Vec::into_bump_slice` method (#15770) (Dunqing)

### 📚 Documentation

- cfae31d allocator: Use `allocator` as var name in examples (#15781) (overlookmotel)

## [0.98.0] - 2025-11-17

### 🚀 Features

- 8a61cfd allocator, ast: Introduce `UnstableAddress` trait (#15700) (overlookmotel)

### 📚 Documentation

- 9eda70f allocator: Improve docs for `Address` methods (#15697) (overlookmotel)

## [0.97.0] - 2025-11-11

### 🚀 Features

- b401708 allocator: Add `Box::as_non_null` method (#15321) (overlookmotel)
- 8d69661 allocator: Add `Address::from_ref` method (#15318) (overlookmotel)

### 🐛 Bug Fixes

- 55b533c allocator: Avoid dereferencing `Box` when obtaining its `Address` (#15322) (overlookmotel)

### ⚡ Performance

- b6f3424 allocator: Add `#[inline(always)]` to trivial `RawVec` methods (#15470) (overlookmotel)
- b5d6360 allocator: `#[inline(always)]` all `Address` methods (#15324) (overlookmotel)
- bfd17fd allocator/address: Add `#[repr(transparent)]` to `Address` (#15312) (overlookmotel)

### 📚 Documentation

- ed0e023 allocator/address: Improve docs for `Address::from_ptr` (#15311) (overlookmotel)



## [0.94.0] - 2025-10-06

### 🚀 Features

- f37b211 allocator: Add `HashSet` (#14212) (sapphi-red)
- 7a1c339 allocator: Add `HashMap::from_iter_in` (#14211) (sapphi-red)

### 📚 Documentation

- 0c14e50 allocator/hashmap: Add comments to `HashMap::from_iter_in` (#14329) (overlookmotel)


## [0.93.0] - 2025-09-28

### 🚜 Refactor

- 7e42b0a syntax: Use allocator HashMap in ModuleRecord fields (#14141) (Boshen)



## [0.91.0] - 2025-09-22

### 🚀 Features

- a14aa79 npm/oxlint: Convert to ES modules (#13876) (Boshen)

### 🐛 Bug Fixes

- 91c88e2 allocator: Fix lint warning building WASM (#13897) (overlookmotel)

### 💼 Other

- fb347da crates: V0.91.0 (#13961) (Boshen)


## [0.91.0] - 2025-09-21

### 🚀 Features

- a14aa79 npm/oxlint: Convert to ES modules (#13876) (Boshen)

### 🐛 Bug Fixes

- 91c88e2 allocator: Fix lint warning building WASM (#13897) (overlookmotel)




## [0.88.0] - 2025-09-15

### 💥 BREAKING CHANGES

- edc70ea allocator/pool: [**BREAKING**] Remove `disable_fixed_size` Cargo feature (#13625) (overlookmotel)

### 🐛 Bug Fixes

- ab51394 raw_transfer: Disable layout assertions on some 32-bit platforms (#13716) (overlookmotel)

### 🚜 Refactor

- b9bef25 allocator/pool: `AllocatorPool::new` always create standard pool (#13624) (overlookmotel)
- a306c6f allocator/pool: Single `AllocatorPool` implementation (#13622) (overlookmotel)
- 99dd1a7 allocator/pool: Share `AllocatorGuard` between pool impls (#13621) (overlookmotel)
- 0dde7f0 allocator/pool: Move resetting into `AllocatorPool::add` (#13620) (overlookmotel)
- a0d7389 allocator/pool: Move `AllocatorPool` into own directory (#13619) (overlookmotel)
- babbaca all: Remove `pub` from modules with no exports (#13618) (overlookmotel)


## [0.87.0] - 2025-09-08

### 🚀 Features

- bb1faf9 allocator: Implement `CloneIn` for `HashMap` (#13562) (overlookmotel)
- a54a4de allocator: Implement `CloneIn` for `Box<[T]>` (#13505) (overlookmotel)
- c1fdcf6 allocator: Add `Vec::into_boxed_slice` method (#13503) (overlookmotel)

### ⚡ Performance

- 6fce49d allocator: Remove bounds checks in `CloneIn` for `Vec` (#13506) (overlookmotel)


## [0.86.0] - 2025-08-31

### 🚀 Features

- e3b6dc0 allocator: Add `Box::from_non_null` method (#13454) (overlookmotel)
- afa0877 allocator: Introduce `BitSet` type (#13449) (overlookmotel)

### 🚜 Refactor

- e6cdaa6 allocator: Add `#[repr(transparent)]` to `Vec` and `Box` (#13457) (overlookmotel)

### ⚡ Performance

- b92fa4f allocator/bitset: Store bits in `Box<[usize]>` (#13455) (overlookmotel)
- f5a742f allocator/bitset: Initialize `BitSet` with `memset` (#13451) (overlookmotel)
- cdfa48d allocator/bitset: Store bits as `usize`s (#13450) (overlookmotel)



## [0.84.0] - 2025-08-30

### 💥 BREAKING CHANGES

- df8e639 allocator: [**BREAKING**] Put `AllocatorPool` behind `pool` feature (#13373) (overlookmotel)



## [0.82.3] - 2025-08-20

### 🐛 Bug Fixes

- f490d27 allocator: Remove unsound `Send` impl and tighten `Sync` requirement for `HashMap` (#13203) (overlookmotel)
- 0815a89 allocator: Remove unsound `Send` impl and tighten `Sync` requirements for `Vec` (#13041) (overlookmotel)
- af3b98e allocator: Remove `Vec::bump` method (#13039) (overlookmotel)
- 9ac418d allocator: Remove `Clone` impl from `Vec` (#13040) (overlookmotel)
- d2e8cb6 allocator: Remove unsound `impl Sync for Allocator` (#13033) (overlookmotel)
- 8264664 allocator: Fix soundness hole in `Allocator::alloc_bytes_start` (#13141) (overlookmotel)

### 🚜 Refactor

- 93eaf5f allocator: Replace `AtomicUsize` with `Cell<usize>` in `AllocationStats` (#13043) (overlookmotel)

### 🧪 Testing

- 792ae31 estree, allocator: Use `default` to create `ESTreeSerializer`s (#13211) (overlookmotel)


## [0.82.2] - 2025-08-17

### 🚀 Features

- 7cf6186 allocator: Add `data_end_ptr` and `set_cursor_ptr` methods to `Allocator` (#13134) (overlookmotel)

### 🚜 Refactor

- f6ac2e6 allocator, napi/parser: Use `usize::is_multiple_of` (#13142) (overlookmotel)
- 51f6c84 allocator: Rename vars and comments in `AllocatorPool` (#13129) (overlookmotel)
- 152f1f9 allocator: Remove `Default` impl for `AllocatorPool` (#13128) (overlookmotel)
- 18ad3c0 allocator: Harden safety of `FixedSizeAllocator::new` (#13124) (overlookmotel)

### 📚 Documentation

- 3048302 allocator: Document all cargo features (#13104) (overlookmotel)



## [0.82.0] - 2025-08-12

### 💥 BREAKING CHANGES

- 128b527 data_structures: [**BREAKING**] Remove `PointerExt` trait (#12903) (overlookmotel)

### 🚜 Refactor

- 4f31b73 allocator: Move allocation tracking code into own module (#12937) (overlookmotel)
- ff1d93b allocator: Do not make `Allocator::bump` field public (#12936) (overlookmotel)
- c072e01 all: Add missing lifetimes in function return types (#12895) (overlookmotel)


## [0.81.0] - 2025-08-06

### 🧪 Testing

- d79f4ec parser: Track number of allocations (#12555) (camchenry)


## [0.80.0] - 2025-08-03

### 📚 Documentation

- 45e2fe8 rust: Fix typos and grammar mistakes in Rust documentation comments (#12715) (Copilot)
- de1de35 rust: Add comprehensive README.md documentation for all Rust crates (#12706) (Copilot)




## [0.78.0] - 2025-07-24

### 🚜 Refactor

- 124d376 allocator: Remove unnecessary `Send` impl for `FixedSizeAllocator` (#12426) (overlookmotel)
- c375981 napi/oxlint: Simplify atomic operations (#12425) (overlookmotel)
- c1b2f48 napi/oxlint: Prevent lint warning in release mode (#12408) (overlookmotel)


## [0.77.3] - 2025-07-20

### 🚀 Features

- 6d2b549 napi/oxlint: Pass AST in buffer to JS (#12350) (overlookmotel)
- b0db2d7 allocator: `FixedSizeAllocator` store flag recording if owned by both Rust and JS (#12381) (overlookmotel)
- bc0fbe5 allocator: `AllocatorPool` store IDs in `Allocator`s (#12310) (overlookmotel)
- de006a1 allocator: Add `Allocator::end_ptr` method (#12330) (overlookmotel)

### 🚜 Refactor

- 319fc3b allocator/fixed-size: Store `alloc_ptr` in the memory block backing the allocator (#12380) (overlookmotel)
- 8fe1aec ast_tools, allocator, napi/parser: Rename vars (#12379) (overlookmotel)
- dfe54b4 allocator: Move all fixed size allocator code into 1 file (#12309) (overlookmotel)



## [0.77.1] - 2025-07-16

### 🐛 Bug Fixes

- 13c5783 allocator: Fix `FixedSizeAllocator` pointer maths (#12299) (overlookmotel)

### 🚜 Refactor

- 04e6a2f allocator: Improve documentation on pointer alignment (#12307) (overlookmotel)
- 2f9bd11 allocator: Fixed size allocator leave space for metadata after arena (#12278) (overlookmotel)
- 39ef911 napi/parser, allocator: Raw transfer: store buffer size and align as consts (#12275) (overlookmotel)
- f130a0c allocator: Disable fixed size allocators on unsupported platforms (#12272) (overlookmotel)

### ⚡ Performance

- cc1e9fc napi/parser: Raw transfer: reduce size of buffer by 16 bytes (#12277) (overlookmotel)


## [0.77.0] - 2025-07-12

### 💥 BREAKING CHANGES

- facd3cd allocator: [**BREAKING**] Remove `vec!` macro (#12206) (overlookmotel)

### 🚀 Features

- 152e59d napi/oxlint: Read source text into start of allocator (#12122) (overlookmotel)
- 8d710a2 allocator: Add `Allocator::alloc_bytes_start` method (#12083) (overlookmotel)
- 704350a allocator: Fixed size allocators (#12082) (overlookmotel)

### 🚜 Refactor

- 6ff6643 allocator: Add error type to `RawVec` (#12204) (overlookmotel)
- a9482f2 allocator: Remove dead code from `Vec` (#12203) (overlookmotel)
- 068669f allocator: Add `AllocatorWrapper` abstraction to `AllocatorPool` (#12081) (overlookmotel)

### 📚 Documentation

- b3a076b allocator: Extend doc comments for `Vec` and `RawVec` (#12205) (overlookmotel)


## [0.76.0] - 2025-07-08

### 💥 BREAKING CHANGES

- 1108a5c allocator: [**BREAKING**] Remove `DerefMut` impl from `AllocatorGuard` (#12077) (overlookmotel)

### 📚 Documentation

- 9cf5552 allocator: Improve doc comments for `AllocatorPool` (#12076) (overlookmotel)

### ⚡ Performance

- d732e85 allocator: `Allocator::from_raw_parts` get offset of chunk footer field as const (#12080) (overlookmotel)


## [0.75.1] - 2025-07-03

### 📚 Documentation

- ff1d42f allocator: Update comments about `bumpalo` version (#12033) (overlookmotel)


## [0.75.0] - 2025-06-25

### 💥 BREAKING CHANGES

- 9a2548a napi/parser: [**BREAKING**] Add `range` option (#11728) (Bacary Bruno Bodian)


## [0.74.0] - 2025-06-23

### 🚀 Features

- f2ce5ad allocator: Add `Allocator::alloc_slice_copy` method (#11822) (overlookmotel)
- 4ba5258 allocator: Add `Allocator::alloc_layout` method (#11821) (overlookmotel)



## [0.73.1] - 2025-06-17

### 🚀 Features

- 38dc614 oxc_linter: Reuse allocators (#11736) (camc314)

### 🚜 Refactor

- 01e52bc allocator: Re-order code (#11759) (overlookmotel)

### 📚 Documentation

- 9fefb46 allocator: Improve `Allocator` code examples (#11670) (overlookmotel)

### ⚡ Performance

- 2641030 allocator: Reduce operations while `Mutex` lock is held in `AllocatorPool` (#11761) (overlookmotel)
- f539f64 allocator: Remove `Arc` from `AllocatorPool` (#11760) (overlookmotel)



# Changelog

All notable changes to this package will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/), and this project does not adhere to [Semantic Versioning](https://semver.org/spec/v2.0.0.html) until v1.0.0.

## [0.72.0] - 2025-05-24

- c16ea02 allocator: [**BREAKING**] Remove `String` (#11262) (overlookmotel)

### Features

- c901b5b allocator: Introduce `StringBuilder` (#11257) (overlookmotel)
- 03390ad allocator: `TakeIn` trait with `AllocatorAccessor` (#11201) (Boshen)
- 4feeeee span: Add `Atom::from_strs_array_in` method (#11261) (overlookmotel)

### Bug Fixes

- 250e56f allocator/vec: Fix unsoundness in `Vec::extend_from_slices_copy` (#11200) (overlookmotel)

### Refactor

- ddcf248 allocator: Use type alias for `InnerVec` (#11209) (overlookmotel)
- cef5452 allocator: `TakeIn::take_in_box` accept any `AllocatorAccessor` (#11216) (overlookmotel)
- 6827543 allocator: `InnerVec` use `Alloc` trait (#11199) (overlookmotel)
- a2ab84b allocator: Introduce `Alloc` trait (#11198) (overlookmotel)
- 8ec0c74 allocator/vec: Access `len` and `cap` fields via getters/setters (#11081) (overlookmotel)

## [0.71.0] - 2025-05-20

### Features

- c60382d allocator/vec2: Change `len` and `cap` fields from `usize` to `u32` (#10884) (Dunqing)

### Performance

- a6057c7 allocator/vec: Remove `SetLenOnDrop` (#11079) (overlookmotel)
- 7e69c08 allocator/vec: Remove `alloc_guard` from `RawVec::from_raw_parts_in` + clarify safety docs (#11073) (overlookmotel)
- 5dcd0f1 allocator/vec2: Reorder `RawVec` fields (#11050) (Dunqing)

### Documentation

- 7c84a56 allocator/vec: Correct safety comments for `RawVec::append_elements` (#11072) (overlookmotel)

### Refactor

- f081757 allocator/vec: Simplify comparison macros (#11178) (overlookmotel)
- b4b7d09 allocator/vec: Remove `RawVec::with_capacity_zeroed_in` (#11177) (overlookmotel)
- 44630a9 allocator/vec: Re-order arguments to `RawVec::from_raw_parts_in` (#11176) (overlookmotel)
- 31c5169 allocator/vec: Rename vars and lifetimes (#11175) (overlookmotel)
- aa76a16 allocator/vec: Re-order methods (#11080) (overlookmotel)
- 2f05c54 allocator/vec: Limit scope of `#[expect(clippy::cast_possible_truncation)]` (#11074) (overlookmotel)
- fc2f040 allocator/vec: Clarify comment (#11071) (overlookmotel)
- 7d54577 allocator/vec2: Move `len` field from `Vec` to `RawVec` (#10883) (Dunqing)

## [0.69.0] - 2025-05-09

### Bug Fixes

- 446d9b3 allocator: `Allocator::from_raw_parts` do not use const assertion for endianness test (#10888) (overlookmotel)

### Refactor

- b16331e ast/estree: Generalize concatenating fields with `Concat2` (#10848) (overlookmotel)

## [0.68.0] - 2025-05-03

### Features

- 4b4b09e allocator: Add `String::set_len` method (#10757) (overlookmotel)
- d5f66fb allocator: Implement `Display` for `Box` (#10731) (overlookmotel)
- 3cd3d23 allocator/vec2: Align `RawVec::reserve` with standard library implementation (#10701) (Dunqing)
- 7f2f247 allocator/vec2: Add specialized `grow_one` method (#9855) (Dunqing)
- 6ce3bbb allocator/vec2: Introduce `extend_desugared` method as `extend` internal implementation (#10670) (Dunqing)

### Performance

- 4eaef66 allocator/vec2: Align min amortized cap size with `std` (#9857) (Dunqing)
- 04e0390 allocator/vec2: Replace `self.reserve(1)` calls with `self.grow_one()` for better efficiency (#9856) (Dunqing)
- 2dc4779 allocator/vec2: Calling `Bump::grow` or `Bump::shrink` at the call site directly instead of calling `realloc` (#10686) (Dunqing)
- b4953b4 allocator/vec2: Resolve performance regression for `extend` by marking reserve as `#[cold]` and `#[inline(never)]` (#10675) (Dunqing)

### Documentation

- c48f6ae allocator: Document cargo features (#10695) (overlookmotel)

## [0.66.0] - 2025-04-23

### Testing

- 227febf allocator: Ignore a slow doc test (#10521) (Dunqing)

## [0.64.0] - 2025-04-17

### Documentation

- 63d4aa6 allocator: Fix quotes in comment (#10353) (overlookmotel)

### Refactor

- e4c80b4 allocator/vec2: Import `handle_alloc_error` function from `allocator_api2` instead of writing a custom one (#9860) (Dunqing)

## [0.63.0] - 2025-04-08

### Features

- c198578 allocator: Add `TakeIn::take_in_box` method (#10169) (Dunqing)

## [0.62.0] - 2025-04-01

### Features

- 8cd7430 allocator: `TakeIn` trait (#9969) (overlookmotel)
- 6a8c2fd allocator/vec2: Align the `retain` method with the standard implementation (#9752) (Dunqing)

### Refactor

- c971328 allocator/vec2: Rename parameters and method name to align with `std` (#9858) (Dunqing)

## [0.61.1] - 2025-03-21

### Features

- bc0670c tasks,oxc_allocator: Add new method clone_in_with_semantic_ids for `CloneIn` trait (#9894) (IWANABETHATGUY)

## [0.61.0] - 2025-03-20

### Features

- 38ad787 data_structures: Add `assert_unchecked!` macro (#9885) (overlookmotel)

## [0.59.0] - 2025-03-18

### Features

- 65643bc allocator: Remove drop operations from Vec2 (#9679) (Dunqing)
- 5cc614a allocator: Replace allocator_ap2's Vec with Vec2 (#9656) (Dunqing)
- caa477c allocator/vec: Remove `ManuallyDrop` wrapper (#9742) (Dunqing)

### Performance

- 17a9320 allocator/vec2: Optimize reserving memory (#9792) (Dunqing)

### Refactor

- d13817e allocator: Improve safety of `String::from_utf8_unchecked` (#9772) (overlookmotel)
- a1a8b93 allocator/vec: Add comment about lifetime bound on `CloneIn` for `Vec` (#9771) (overlookmotel)

## [0.58.0] - 2025-03-13

- f2b0cc1 allocator: [**BREAKING**] Remove `Vec::into_boxed_slice` method (#9735) (Dunqing)

### Features

- 65d9662 allocator: Add `Vec2::retain_mut` method (#9655) (Dunqing)
- 3943563 allocator: Connect `Vec2` module and make it compile (#9647) (Dunqing)
- 3d4400c allocator: Add `Vec2` (#9646) (Dunqing)

### Performance

- 89b6e4c allocator: Remove overflow checks from `String::from_strs_array_in` (#9650) (overlookmotel)

### Documentation

- daf7a1e allocator/vec: Fix link in doc comment for `Vec2` (#9729) (overlookmotel)

### Refactor

- 5c5e010 allocator/vec: Disable lint warnings in `vec2` files (#9730) (overlookmotel)
- 6c86961 allocator/vec: Comment out feature-gated methods (#9728) (overlookmotel)

### Testing

- ed6fcf2 allocator: Fix tests (#9727) (overlookmotel)

## [0.57.0] - 2025-03-11

### Documentation

- 31a2618 allocator: Add safety constraint for `String::from_raw_parts_in` (#9640) (overlookmotel)

### Refactor

- 44101bd allocator: Refactor and improve safty comments of `String::from_strs_array_in` (#9639) (overlookmotel)

## [0.56.1] - 2025-03-07

### Features

- 8b51a75 allocator: Add `String::from_strs_array_in` (#9329) (Dunqing)

## [0.55.0] - 2025-03-05

### Features

- d55dbe2 ast/estree: Raw transfer (experimental) (#9516) (overlookmotel)

## [0.53.0] - 2025-02-26

### Refactor

- d94fc15 allocator: Reduce scope of `unsafe` blocks (#9319) (overlookmotel)
- b09249c ast/estree: Rename serializers and serialization methods (#9284) (overlookmotel)

## [0.52.0] - 2025-02-21

- 216b33f ast/estree: [**BREAKING**] Replace `serde` with custom `ESTree` serializer (#9256) (overlookmotel)

### Features


### Documentation

- 3414824 oxc: Enable `clippy::too_long_first_doc_paragraph` (#9237) (Boshen)

### Refactor

- e32d6e2 allocator, linter: Shorten `serde` impls (#9254) (overlookmotel)

## [0.49.0] - 2025-02-10

### Styling

- a4a8e7d all: Replace `#[allow]` with `#[expect]` (#8930) (overlookmotel)

## [0.48.0] - 2025-01-24

### Features

- 2a2ad53 allocator: Add `Allocator::capacity` and `used_bytes` methods (#8621) (overlookmotel)
- 6801c81 allocator: Add `Allocator::new` and `with_capacity` methods (#8620) (overlookmotel)

### Performance

- 787aaad allocator: Make `String` non-drop (#8617) (overlookmotel)

### Documentation

- c1d243b allocator: Improve docs for `Allocator` (#8623) (overlookmotel)
- 01a5e5d allocator: Improve docs for `HashMap` (#8616) (overlookmotel)
- 87568a1 allocator: Reformat docs (#8615) (overlookmotel)

### Refactor

- ae8db53 allocator: Move `Allocator` into own module (#8656) (overlookmotel)
- 0f85bc6 allocator: Reduce repeat code to prevent `Drop` types in arena (#8655) (overlookmotel)
- de76eb1 allocator: Reorder `Box` methods (#8654) (overlookmotel)

## [0.47.0] - 2025-01-18

- fae4cd2 allocator: [**BREAKING**] Remove `Vec::into_string` (#8571) (overlookmotel)

- 95bc0d7 allocator: [**BREAKING**] `Allocator` do not deref to `bumpalo::Bump` (#8569) (overlookmotel)

### Features

- bf4e5e1 allocator: Add `HashMap` (#8553) (overlookmotel)

### Bug Fixes

- e87c001 allocator: Statically prevent memory leaks in allocator (#8570) (overlookmotel)

### Performance

- 76ea52b allocator: Inline `Box` methods (#8572) (overlookmotel)
- 93df57f allocator: `#[inline(always)]` methods of `Vec` which just delegate to `allocator_api2` (#8567) (overlookmotel)
- 5a28d68 allocator: `#[inline(always)]` methods of `HashMap` which just delegate to `hashbrown` (#8565) (overlookmotel)

### Documentation

- fa1a6d5 allocator: Update docs for `Vec` (#8555) (overlookmotel)

### Refactor

- ac05134 allocator: `String` type (#8568) (overlookmotel)
- 68fab81 allocator: Rename inner `Vec` type (#8566) (overlookmotel)

## [0.45.0] - 2025-01-11

### Features

- 6c7acac allocator: Implement `IntoIterator` for `&mut Vec` (#8389) (overlookmotel)
- 06e1780 minifier: Improve `StatementFusion` (#8194) (Boshen)

### Bug Fixes

- eb25bc0 allocator: Fix lifetimes on `IntoIterator` for `Vec` (#8388) (overlookmotel)

## [0.43.0] - 2024-12-21

### Features

- 75b775c allocator: `Vec<u8>::into_string` (#8017) (overlookmotel)
- 8547e02 ast: Implement `allocator_api2` for `Allocator` (#8043) (Boshen)

### Performance

- 414e828 semantic: Allocate symbol data in Allocator (#8012) (Boshen)

## [0.39.0] - 2024-12-04

### Bug Fixes

- 896ff86 minifier: Do not fold if statement block with lexical declaration (#7519) (Boshen)

## [0.37.0] - 2024-11-21

### Features

- 39afb48 allocator: Introduce `Vec::from_array_in` (#7331) (overlookmotel)

## [0.34.0] - 2024-10-26

### Features

- 419343b traverse: Implement `GetAddress` for `Ancestor` (#6877) (overlookmotel)

### Refactor

- adb5039 allocator: Add `impl GetAddress for Address` (#6891) (overlookmotel)

## [0.33.0] - 2024-10-24

- e1c2d30 allocator: [**BREAKING**] Make `Vec` non-drop (#6623) (overlookmotel)

### Bug Fixes


### Refactor

- ab8aa2f allocator: Move `GetAddress` trait into `oxc_allocator` (#6738) (overlookmotel)

## [0.32.0] - 2024-10-19

### Features

- 5ee1ef3 allocator: Add `Vec::into_boxed_slice` (#6195) (DonIsaac)

### Documentation

- 9f555d7 allocator: Clarify docs for `Box` (#6625) (overlookmotel)
- 06e75b0 allocator: Enable lint warnings on missing docs, and add missing doc comments (#6613) (DonIsaac)

## [0.31.0] - 2024-10-08

### Performance

- 5db9b30 allocator: Use lower bound of size hint when creating Vecs from an iterator (#6194) (DonIsaac)

### Refactor

- f7d1136 allocator: Remove unnecessary `Vec` impl (#6213) (overlookmotel)

## [0.30.2] - 2024-09-27

### Documentation

- 3099709 allocator: Document `oxc_allocator` crate (#6037) (DonIsaac)

## [0.27.0] - 2024-09-06

### Features

- e8bdd12 allocator: Add `AsMut` impl for `Box` (#5515) (overlookmotel)

## [0.25.0] - 2024-08-23

### Refactor

- a4247e9 allocator: Move `Box` and `Vec` into separate files (#5034) (overlookmotel)

## [0.24.3] - 2024-08-18

### Refactor

- a6967b3 allocator: Correct code comment (#4904) (overlookmotel)
- 90d0b2b allocator, ast, span, ast_tools: Use `allocator` as var name for `Allocator` (#4900) (overlookmotel)

## [0.24.2] - 2024-08-12

### Features

- 8e10e25 allocator: Introduce `Address` (#4810) (overlookmotel)

## [0.24.0] - 2024-08-08

### Features

- 23b0040 allocator: Introduce `CloneIn` trait. (#4726) (rzvxa)

## [0.23.0] - 2024-08-01

### Performance

- 4c6d19d allocator: Use capacity hint (#4584) (Luca Bruno)

## [0.22.0] - 2024-07-23

### Refactor

- 504daed allocator: Rename fn params for `Box::new_in` (#4431) (overlookmotel)

## [0.17.2] - 2024-07-08

### Features

- 115ac3b allocator: Introduce `FromIn` and `IntoIn` traits. (#4088) (rzvxa)

## [0.15.0] - 2024-06-18

### Features

- 8f5655d linter: Add eslint/no-useless-constructor (#3594) (Don Isaac)

## [0.13.0] - 2024-05-14

### Refactor

- 7e1fe36 ast: Squash nested enums (#3115) (overlookmotel)

## [0.12.5] - 2024-04-22

### Refactor

- 6bc18e1 bench: Reuse allocator in parser + lexer benchmarks (#3053) (overlookmotel)

## [0.12.4] - 2024-04-19

### Features

- 063b281 allocator: Make `Box`'s PhantomData own the passed in `T` (#2952) (Boshen)

## [0.6.0] - 2024-02-03

### Documentation

- a1271af allocator: Document behaviour of `Box` (Boshen)

## [0.5.0] - 2024-01-12

### Features

- a6d9356 allocator: Add `From` API (#1908) (Boshen)

## [0.4.0] - 2023-12-08

### Refactor

- 1a576f6 rust: Move to workspace lint table (#1444) (Boshen)

## [0.2.0] - 2023-09-14

### Refactor
- 12798e0 Improve code coverage a little bit (Boshen)- fdf288c Improve code coverage in various places (#721) (Boshen)

