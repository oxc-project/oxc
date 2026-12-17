# Coding agent guides for `crates/oxc_formatter_core`

## Overview

Language-agnostic formatting infrastructure.

Every language-specific formatter in the oxc ecosystem builds on this crate.
It owns the IR and the printing pipeline; it knows nothing about any concrete language (no comment placement rules, no quote rules, those live in the consumer crates).

### The IR ("Document") and pipeline

Formatting is two stages:

1. A consumer crate walks its AST and builds an IR, a tree of `FormatElement`s using the `builders` and the `write!` / `format_args!` macros
2. The `Printer` consumes that IR plus `PrinterOptions` and produces the output string, deciding line breaks, indentation, and group expansion

Key IR pieces are all exported from the crate root.

Every scope `Tag` acts on the line breaks inside it, never on the content (the `indent` rustdoc has the examples and the rationale).

The semantics of each building block live in the `write/builders.rs` rustdocs.
e.g. the mechanisms for verbatim multi-line content (`exact_line_breaks()` for blank runs exempt from newline collapsing, `literal_line_break()`, multiline `text()`, `text(..).without_expand_parent()`, and `mark_as_root` / `embedded_root` / `dedent_to_root`), with the non-obvious behaviors pinned by printer tests verified against Prettier's `printDocToString`.

A newline inside a `Text` has two readings, and the IR keeps the `Text` one element (with its width flags) for both:

- Raw (the default): it prints as is, at column 0, as Prettier prints a string
- Inside an `embedded_root` (a host around another language's IR): it resumes at the embedding, as Prettier's `replaceEndOfLine()` makes it a literal line
  - A blank line takes no indention there, as after any literal line (Prettier's literal line writes it, never trimmed)
  - A host never rewrites a child's `Text` into lines: that would drop its `without_expand_parent()`, which `map_text_in_ir` keeps on the texts it rewrites

A `Text`'s line break is `\n` only:

- A `\r` is forbidden (`debug_assert_no_cr_line_break`), so verbatim source goes through `normalize_newlines` / `normalize_newlines_in` (CR / CRLF to LF) first
- A language's other line terminators (JS's U+2028 / U+2029) are plain characters to the IR: they stay as written, as Prettier keeps them
  - Turning one into `\n` would break a string literal holding it

Every Prettier doc primitive its own language printers emit has a counterpart here; composite ones translate rather than port 1:1:

- `hardlineWithoutBreakParent` is `hard_line_break().without_expand_parent()`
- A `softline` after a `line` (a blank line only when the group breaks, the printer here merges line breaks) is `if_group_breaks(&empty_line().without_expand_parent())`
- `conditionalGroup` is `best_fitting!`: same expansion boundary, same flat-first variant trial.
  Prettier's own doesn't switch variants on inner breaks either ("the user is expected to manually handle what breaks");
  that manual wiring is `ifBreak({groupId})` there and `if_group_breaks(..).with_group_id(..)` here
  See `oxc_formatter_yaml`'s `mapping_item.rs` for the full pattern.
  Oxfmt's Doc→IR mechanical conversion maps `expandedStates` to the same `BestFitting` primitive.
- A string `align` is `prefix_align()` (a visible token) or `space_align()` (spaces, which stay spaces under `useTabs` where a number `align` becomes a tab)

### The printer never trims

Unlike Prettier's `printDocToString`, this printer emits exactly what was written:
end-of-line whitespace never appearing in the output is guaranteed by construction (pending space/indention, no indention on blank lines), not by a trimming pass.
An empty line's indention is written only when content claims it, whatever line break ends the line: a hard line, a literal line, or a newline inside a multi-line `Text`.
Text/Token content is the emitter's responsibility, language crates write their values pre-trimmed.

NOTE: The printer's runtime optimizations (pending-space dedup, consecutive-hardline merging, this no-trim rule, ...) are mirrored downstream by `apps/oxfmt`'s `prettier_compat` (IR ↔ Prettier Doc interop; kept there because core never learns Prettier-as-a-system).
When changing printer runtime behavior, update that mirror in the same PR; oxfmt's conformance is the backstop that catches drift.

### Choosing a staging buffer

Every `Formatter` of a format run writes into one element stack owned by the `FormatState`.
The stack is in the arena, and the root formatter's elements at its bottom become the document without a copy;
what nested formatters stage on top of them leaves as exactly-sized copies.
The arena is a bump allocator and never reclaims, so a vector grown in it strands every grown-out-of allocation for the rest of the format run:
reserve the root's room up front (`Formatter::with_capacity`).
Pick by what you're building:

- Root document (feeds `Document::new` / `EmbeddedIr`): `Formatter::new` / `Formatter::with_capacity`, finished with `Formatter::into_vec`
- Unknown-length staging that ends interned/sliced: `Formatter::intern` / `Formatter::format_to_vec`
  - a nested formatter appends past its parent's elements and drains them before the parent writes again (LIFO)
  - for `BestFitting` variants, `best_fitting_variant` already wraps this (entry tags + staging in one place)
- Accumulating across interleaved `write()` calls (multiple builders open at once), or staging that must release the formatter between writes and consumption: `ScratchBuffer` (one per accumulator)
  - write through `ScratchBuffer::write`, finish via `Formatter::intern_elements` (or re-emit via `ScratchBuffer::drain`, abandon via `ScratchBuffer::discard`)
  - the element stack's LIFO rule rules out a nested formatter there (see the JSX child-list builders and `AssignmentLike` in `oxc_formatter`)
- Known-length sequences: build exact-sized directly (e.g. `ArenaVec::from_iter_in`)

`Formatter::intern` and `BestFitting` already stage this way; consumer crates get this for free.

Interning does not make content shared for every IR walk:
`Formatter::intern` / `intern_exact` return a single element as-is, not wrapped in `Interned`,
and the printer's group analysis (`format_element/flat.rs`) caches per group only.
So a single `BestFitting` placed in both variants of an outer `best_fitting!` is walked once per variant (2^depth when nested);
prefer one group with conditional content over duplicating children into variants.

### Shrinking the IR

A perf change may write adjacent pieces as one text (a source slice), or drop a group / fill that decides nothing, when the output stays byte-identical.
The printer cannot tell:

- Widths add up across a boundary with an ASCII character other than a keycap base (`#`, `*`, a digit) on either side (FORMATTER_POLICY.md "Text width")
- `fits_text` measures a multiline text up to its first line break and `print_text` tracks the column through it, joined or not
- A group around a single group decides as its content does (its id still has to exist where a condition reads it); so does a fill of one entry, with no separator to decide

A group with no line break inside still decides something:
its start, printed in break mode, measures the rest of the line and clears a pending re-measure (`measured_group_fits`, Prettier's `shouldRemeasure`),
which a line break or a multiline text printed in flat mode leaves behind.
Without it, the next flat group measures instead and can break where it printed flat, so `oxc_formatter`'s `tests/fixtures/js/jsx/issue-27496.jsx` changes when such groups are dropped.

What walks the texts after formatting (every `map_text_in_ir` caller, and placeholder substitution) sees each text alone,
or with the next text of its slice when only tags lie between (`NextText`, for a `${` to escape),
so a joined boundary must not form what it looks for, and a split one must not split it beyond that (across a line or interned content, a placeholder's sentinel at all).

### Generic context design

The core is parameterized over a consumer-supplied context so it stays language-agnostic:

- `FormatContext` trait: no lifetime parameter
  - (avoids `oxc_allocator`'s `'ast` propagating through struct bounds and blocking anonymous lifetimes)
  - The allocator lives on `FormatState`, not the context
- `FormatOptions` trait:
  - `as_print_options() -> PrinterOptions` is provided from the getters
  - Core option types: `IndentStyle`, `IndentWidth`, `LineWidth`, `LineEnding` (exactly the `PrinterOptions` inputs; see the boundary section below)
  - `CoreFormatOptions`: the four bundled, for handing them across a host boundary (config resolver → language options) in one piece;
    - `apply_core` is the write half of the trait's read-only getters
- `Format<'ast, C>` trait + `FormatState<'ast, C>`, `Formatted<'ast, C>`, `Formatter<'buf, 'ast, C>`
  - All generic over the context `C`, consumers add a `C` bound only on `impl` blocks
  - Not on struct definitions, and typically define a `type FooFormatter<…> = Formatter<…, FooContext<…>>` alias to keep lifetimes aligned

### Embedded-language infrastructure (`session/`)

`FormatSession` / `FormatDispatcher` / `DispatchRequest` / `EmbeddedIr` let one formatter's IR be built inside another's document (e.g. graphql-in-js).
The contracts live in the `session/` rustdocs and on `builders::host_frame` / `builders::host_part`; the design rules that span them:

- The orchestrator (oxfmt) assembles the dispatcher; formatter crates only call `FormatSession::dispatch`
- Parent and child share one arena, one `GroupId` space and one Tailwind class scope, so a child's IR is written as-is (no remap)
- Data flows parent→child only: a child answers with `EmbeddedIr`, `PreserveOriginal` or a syntax error, and the host decides what to do with it
  - `PreserveOriginal` is a deliberate keep, `Err` an operational failure: callers degrade the same way, but never conflate them at the source
- Only language-pair specific data crosses as `dyn Any`, core never learns concrete languages:
  - When the parent picks the child language, it passes the pair's own data (css-in-js's `CssInJsTemplate`, html-in-js's `HtmlInJsTemplate`)
  - When it cannot (a Markdown code block's name resolves in the host), it passes a fact about itself to every child,
    and the host translates it into the pair's data once the child language is known (`XxxInMarkdownCodeBlock` → JS's `JsRoot::Program`)
- A host's stand-ins for its own parts (css-in-js's `${}`, html-in-js's) are a `Placeholder`:
  core owns its grammar (`{prefix}{index}{suffix}`), the host its affixes (one definition, on the pair's context type) and the substitution (`map_text_in_ir`)
  - A child whose layout must see a part's content gets the part's IR as `DispatchRequest::preformatted` instead, and writes it at the hole itself
- Host IR written inside a child's IR resolves against the host's roots:
  every such piece is a `host_part`, and every dispatch receiving parts is wrapped in a `host_frame` where the host writes it
- A host escaping the child's text for its own string context (a JS template literal, HTML's `</script`) rewrites the child's IR (`map_text_in_ir`), not the printed text:
  an escape widens its text, which the layout counts before printing
  - Escaping in the printer was prototyped and rejected: the widths still needed this IR walk, on top of the printer's bookkeeping
  - A sequence the child prints from two texts is matched with the next one (`NextText`)

## What belongs in core (the boundary)

Five admission domains, five rules; the numbers are reference labels, not a dependency stack (e.g. the engine's `FormatState` holds a domain-(4) `FormatSession`).
A type/fn that fits none of them belongs in a consumer crate.

- (1) engine: The IR + Printer + the option types the `Printer` actually consumes
  - `PrinterOptions`: `IndentStyle`, `IndentWidth`, `LineWidth`, `LineEnding`
  - Split by pipeline stage: `write/` (IR construction), `format_element/` (the IR + the `Formatted` artifact), `printer/` (printing; knows only `PrinterOptions`)
  - `context/` sits beside them as the consumer contract (`FormatContext` / `FormatOptions` + the core option types); its `as_print_options()` produces the printer's inputs

Admission: the printing phase consumes it. "Shared by all languages" is NOT a reason on its own.

- (2) `source/`: Source-side access mechanics (`SourceText`, `SpanCursor`, `rebase_labels`, `restore_crlf_labels`)

Admission: the structure makes no output decision by itself; language differences arrive as data (offsets, the item type), never as parameters encoding grammar or policy.

- (3) `spec/`: Shared formatter behaviors reused across language formatters

The domain is defined by what it is, not by Prettier.

Three gates, all required and note "shared across languages" describes what lives here but is not the admission test.
The gates are:

1. pure functions only (no option/config types),
2. language differences arrive as explicit parameters, never hidden defaults or baked-in language rules,
3. nothing is re-aliased as a language's public config type.

Import discipline (convention): `spec/` only imports `std`, `cow-utils`, etc.

A pure predicate over text shared by design (e.g. `is_suppression_marker`: all formatters honor the same ignore directives) is a desired contract and belongs here.
Unlike option types like `QuoteStyle`, where sharing would encode a coincidental contract that breaks when languages diverge.

- (4) `session/`: per-run host services, transported opaquely (`SessionServices`: dispatcher / string embedder / Tailwind sorter)

Admission: core stores the service and hands it back (or applies it mechanically at finalize);
every value crossing the closure boundary is an opaque string/vec, never a language enum or an option type, and core makes no decision from the result;
the one policy it applies is the run's off flag (`embedded_languages_off`: every dispatch kept as written but a part the host marks as its own language), which names no language.
The embedded-IR helpers there (`map_text_in_ir`, `Placeholder`) are the same kind: mechanical rewrites and a placeholder grammar any host uses, which name no language.
`string_embedder` additionally carries an exit criterion: it is removed when its one consumer, JSDoc fences, can express their re-embedding in IR (`apps/oxfmt`'s AGENTS.md); until then it is the string-out channel's transport.

- (5) `envelope/`: IR-composing behavior shared by document-envelope hosts (`write_front_matter`)

Admission: the host opts in by CALLING, and every language difference arrives as a data parameter (`embeddable_languages`); core asserts nothing about what the names mean. Unlike `spec/`, this domain writes IR and drives the dispatcher.

`spec/front_matter.rs` shows the same line from the envelope side:
core owns pure detection (`parse_front_matter`, a Prettier `front-matter/parse.js` port) and byte-preserving blanking; the IR half is domain (5).
What the header language MEANS stays host policy: a host opts in by calling and passes its embeddable set as data.
Astro's leading `---` is a JS component script, not YAML, so its host simply never calls — a central "every `---` is YAML" rule cannot exist in core.

Parameterizing language differences (sharpened gate 2), when a shared helper needs to vary per language:

- a value / classifier / data parameter keeps it in core (core asserts nothing)
  - e.g. `normalize_string` takes a raw quote byte, `SourceText` takes byte offsets
- a parameter that would have to encode the language's grammar / logic structure is the language smuggled in disguise → it belongs in the consumer

`SourceText` follows this line. Core owns mechanical, offset-keyed access only (slicing, raw-byte lookups).
Lexical-semantic scanning whose answer is language-defined, what counts as a newline (U+2028/U+2029), a comment, or ASI/parens trivia lives in the consumer (`oxc_formatter`'s `SourceTextExt`), not here.

Newline-adjacent helpers split along the same line:

- `spec/gap.rs` is the shared gap classifier for the CR, LF and CRLF terminator family
  - It takes a raw `&[u8]` slice, never offsets (`SourceText` addresses), `spec/` interprets, consumers compose the two at the call site
- Precedent for gate 2: json/js measure gaps under ECMAScript lexis (LS/PS terminators, blanks before a separator comma ignored)
  - So they keep their own helpers instead of a parameter here

`SpanCursor<T: GetSpan>` follows the same split from the position side:
core owns the span-ordered cursor mechanics; what the items mean (comments) and where they are placed stay consumer-owned.

Quote-style options, comment rules, and the like are likewise consumer-owned.

## Verification

This crate has basic tests only of its own, it is exercised through its consumers' fixture tests and oxfmt's conformance.
The fixture-test infrastructure those consumers use lives in `crates/oxc_formatter_tests`.

The printer's fast paths for a group with a flat summary (`format_element/flat.rs`) are checked by its own tests:

- Every printer test prints its document with the summaries, then again without them, and requires the same output
- A summary is only sound if printing the group flat leaves the printer as the normal path does:
  a tag whose effect outlives the group (a level `dedent`, an indent left on the stack) gives no summary
- A change to what gives a summary, or to how the normal path prints flat, comes with a printer test of the IR shape it concerns,
  written by hand when the builders cannot write it (content that crosses an `Interned`)
