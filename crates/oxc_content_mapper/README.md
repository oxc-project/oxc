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

## Declarations

With `oxc_isolated_declarations`, a mapped file becomes a `.d.ts` file without a type checker. The mapper has to write explicit types, as `@sveltejs/ts-content-mapper` does when the `isolatedDeclarations` compiler option is on. `@vue/content-mapper` does not: its default export is inferred, which is reported as TS9037.

The mapped text is not runtime code. Compiling a component to JavaScript stays with its framework's compiler.

## Other users

Only the transform is in scope here, but nothing in this crate is specific to it. A linter can use the same `MappedFile` to see the code of a template and report in the original file.

## Limits

- Source maps are not composed with the mappings.
- The crate does not apply diagnostic directives. They are for type checkers.

## Changes needed in content mappers

[`upstream/`](upstream/) records what a mapper needs to work as a pure transform, to be proposed to its maintainers.
