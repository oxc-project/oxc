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
and `Document::propagate_expand` caches per `Interned` only.
So a single `BestFitting` placed in both variants of an outer `best_fitting!` is walked once per variant (2^depth when nested);
prefer one group with conditional content over duplicating children into variants.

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

`FormatSession` / `FormatDispatcher` / `DispatchRequest` / `EmbeddedIr` let one formatter's IR be built inside another's document (e.g. graphql-in-js):

- The orchestrator (oxfmt) assembles the dispatcher, mapping language names to formatter implementations (or a Prettier fallback)
  - Formatter crates only invoke it via `FormatSession::dispatch`
- Parent and child share one arena, one `GroupId` space, and one Tailwind class scope through the session
  - A child adds classes straight into the parent's index space, so its doc is written as-is (no remap)
  - A root formatter opens a fresh scope (`with_new_tailwind_scope`) and sorts it when finalizing its `Document` (`take_sorted_tailwind_classes`)
- A language crate's `format_to_ir` entry returns `EmbeddedIr`, one shape for every child language, no per-crate tuples
  - The dispatcher answers with it as-is (`DispatchResponse::Formatted`): data flows parent→child only, a child reports nothing back
    but a syntax error in a part of the host's own language (below)
- Only language-pair specific data crosses as `dyn Any`, core never learns concrete languages:
  - When the parent picks the child language, it passes the pair's own data (css-in-js's `CssInJsTemplate`, html-in-js's `HtmlInJsTemplate`)
  - When it cannot (a Markdown code block's name resolves in the host), it passes a fact about itself to every child,
    and the host translates it into the pair's data once the child language is known (`XxxInMarkdownCodeBlock` → JS's `JsRoot::Program`)
- `FormatSession` (`session/mod.rs`) is the execution unit:
  - One arena, one shared `GroupId` space (`Arc<UniqueGroupIdBuilder>`), one Tailwind class scope (`Rc<RefCell<Vec<String>>>`), the host's `SessionServices`, and the input's envelope semantics (`InputKind`), usable by standalone roots and dispatched children alike
  - `SessionServices` names the three per-run duties, one field each: `dispatcher` (IR channel), `string_embedder` (string-out channel, `(language, code, print_width)`; temporary, see domain (4)'s exit criterion), `tailwind_sorter` (print-time batch sort). Core only transports them,
    but for `embedded_languages_off`, which `dispatch` applies (`FormatSession::formats_embedded_languages`)
  - `FormatSession::dispatch_to_string(request, printer_options)` is the string-out counterpart of `dispatch` (caller supplies the printer options; `Ok(None)` = deliberate keep; see its rustdoc)
  - `FormatState` holds one (`new_with_session`; plain `new` wraps a service-less `PhysicalFile` session), and `Formatter::session()` exposes it during a write
- A dispatch states its request as `DispatchRequest` (language, text, `InputKind`, pair-specific context) and yields `Result<DispatchResponse, String>`:
  - `DispatchResponse::PreserveOriginal` is the DELIBERATE "keep the source as-is" answer (unsupported language, child parse failure, no dispatcher installed, `embeddedLanguageFormatting: off`); `Err` is reserved for operational failures (transport / internal, recursion limit)
  - Optional-embed callers degrade the same way for both, but never conflate them at the source
  - A part in the host's own language (`DispatchRequest::host_language`: Astro's frontmatter and `{}`, whose code is JS) is no embedded language:
    it formats under `off`, and its syntax error (`DispatchResponse::SyntaxError`, its labels in the request's text) fails the host's format
  - A child reports a syntax error whatever the part, and a part that parses but does not format as `PreserveOriginal` (a host language's too): the host decides what a syntax error is
  - `FormatSession::dispatch` owns the no-dispatcher case, `embeddedLanguageFormatting: off` and the recursion limit (`MAX_DISPATCH_DEPTH`), and runs the callback on a `derive_child`ed session
- A host that puts stand-ins for its own parts in the code it dispatches (css-in-js's `${}`, html-in-js's) uses `Placeholder` (`session/placeholder.rs`):
  core owns its grammar (`{prefix}{index}{suffix}`, found in the child's IR, in order), the host its affixes and the substitution (`map_text_in_ir`)
  - The affixes are the host's, one definition: the pair's context type holds them (`CssInJsTemplate::PLACEHOLDER`, `HtmlInJsTemplate::PLACEHOLDER`),
    and the dispatcher hands them to the child with the request; a child whose parser fixes part of the form asserts it (css-in-js's backticks, oxc-css-parser's)
  - A marker of one form is a `Placeholder` const; one composed per dispatch passes its prefix and a test for a whole one instead (html-in-js's, its dispatch depth in it)
  - A child whose layout must see a part's content (JS deciding while it builds its IR) gets the part's IR as `DispatchRequest::preformatted` instead,
    and writes each part at the node starting at its offset itself: the write-in sibling of `FormatElement::EmbedPlaceholder`, which the host substitutes after.
    The host masks what the child cannot parse (the part as a node of its own), and gives where the text is in its source and the masked texts as they print,
    which the child prints from where it prints the text as written
  - A child that reads a parent's learns it from the dispatch context (html-in-js's, which an HTML part passes on to an HTML body in it as its own marker);
    a host that finds its own coming back through another child needs none (JS knows html-in-js's in a `<script>`, `is_html_placeholder`)
- A host's IR written inside a child's is the host's, not the child's: it resolves against the host's roots (`builders::host_frame`, `builders::host_part`)
  - Root-relative IR (a multi-line `Text`'s newlines, `literal_line_break`, `dedent_to_root`) resolves by its position at print time, its meaning is its emitter's:
    a host's `${}` substituted inside a child's root (a Markdown code block's `embedded_root`) would move on every pass
  - Every host piece written inside child IR is a `host_part`, whatever puts it there:
    a placeholder substituted after (html-in-js's `Text` ones, css-in-js's `EmbedPlaceholder`) or a `preformatted` slice the child writes at a hole
  - Every dispatch whose child IR receives parts is wrapped in a `host_frame` where the host writes it, outside any root the host adds for that child:
    only the host knows which roots are its own, so neither the dispatch nor the substitution can place it
  - Both carry the host's dispatch depth, so a part finds its own host's frame through the frames of hosts nested in between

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

Output targets Prettier compatibility, but the domain is defined by what it is, not by Prettier.

- (4) `session/`: per-run host services, transported opaquely (`SessionServices`: dispatcher / string embedder / Tailwind sorter)

Admission: core stores the service and hands it back (or applies it mechanically at finalize);
every value crossing the closure boundary is an opaque string/vec, never a language enum or an option type, and core makes no decision from the result;
the one policy it applies is the run's off flag (`embedded_languages_off`: every dispatch kept as written but a part the host marks as its own language), which names no language.
The embedded-IR helpers there (`map_text_in_ir`, `Placeholder`) are the same kind: mechanical rewrites and a placeholder grammar any host uses, which name no language.
`string_embedder` additionally carries an exit criterion: it is removed when the host's string-out consumers (JSDoc fences) can express their re-embedding in IR (see `apps/oxfmt`'s AGENTS.md for that half; html, the other half, has an IR-capable formatter now); until then it is the string-out channel's transport.

- (5) `envelope/`: IR-composing behavior shared by document-envelope hosts (`write_front_matter`)

Admission: the host opts in by CALLING, and every language difference arrives as a data parameter (`embeddable_languages`); core asserts nothing about what the names mean. Unlike `spec/`, this domain writes IR and drives the dispatcher.

Three gates, all required and note "shared across languages" describes what lives here but is not the admission test.
The gates are:

1. pure functions only (no option/config types),
2. language differences arrive as explicit parameters, never hidden defaults or baked-in language rules,
3. nothing is re-aliased as a language's public config type.

Import discipline (convention): `spec/` only imports `std`, `cow-utils`, etc.

A pure predicate over text shared by design (e.g. `is_suppression_marker`: all formatters honor the same ignore directives) is a desired contract and belongs here.
Unlike option types like `QuoteStyle`, where sharing would encode a coincidental contract that breaks when languages diverge.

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
