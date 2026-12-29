# Oxc Content Mapper

Language-agnostic core for [TypeScript content mappers](https://github.com/microsoft/TypeScript/blob/main/docs/content_mappers/intro_content_mappers.md). Experimental and unpublished.

## Overview

A content mapper turns one file of another language (Vue, Svelte, Astro, ...) into TypeScript text plus mappings back to that file. This crate takes that result, validates it, and lets any Oxc tool work on the text while reporting positions in the original file.

Like isolated declarations, the transform is meant to be pure: one file and its options in, one result out. It needs no type information, project or file system.

## Who owns what

- **Language maintainers** own their content mapper, such as `@vue/content-mapper`. Oxc does not implement transforms for these languages.
- **This crate** owns the contract: the result types, their validation, UTF-16 conversion, and mapping spans and diagnostics to the original file. `MappedTextBuilder` helps to write a mapper in Rust.
- **A type checker** (`tsc`, `tsrs`) finds type errors in the text. This crate does not check types.

## Usage

```rust
let result: TransformResult = serde_json::from_str(&json)?;
let file = MappedFile::new(result, original_text, PositionEncoding::Utf16)?;
let source = &file.source;

let parsed = Source::from_str(&source.text, source.source_type()?, &allocator).parse();
let diagnostics = source.map_diagnostics(parsed.diagnostics);
```

`examples/content_mapper.rs` is a complete program.

## Limits

- Generating `.d.ts` files from Vue's output does not work: its default export is inferred, so `oxc_isolated_declarations` reports TS9037. The mapper would have to write an explicit type.
- Source maps are not composed with the mappings.
- The crate does not apply diagnostic directives. They are for type checkers.

## Changes needed in content mappers

[`upstream/`](upstream/) records what a mapper needs to work as a pure transform, to be proposed to its maintainers.
