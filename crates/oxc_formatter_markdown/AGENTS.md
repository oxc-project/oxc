# Coding agent guides for `crates/oxc_formatter_markdown`

Follow @../oxc_formatter_core/FORMATTER_POLICY.md , this file holds only the Markdown-specific rules.
Known divergences live in DIVERGENCES.md.

## Overview

Markdown formatter on `oxc_formatter_core`.
Entry points and their contracts are documented in `src/format.rs`.

Parses with [`oxc-markdown-parser`](https://github.com/oxc-project/oxc-markdown-parser).
Parse behavior targets micromark (what Prettier parses with); its AGENTS.md / DIVERGENCES.md are the reference.
Style facts (markers, fence kind, setext, break kind, list padding, ...) are AST fields and `ParserReturn::blanks` lists the blank lines,
so the printer never re-derives layout from the source text.
Formatter policy (sentence splitting, CJK, aligned lists, escaping) stays here.

Container columns (list item, footnote, indented code) are `space_align`, never `align`:
the next parse strips exactly those columns and a tab spans up to 4,
while an `align` becomes a tab under `useTabs` once an `indent` or a blockquote prefix follows it.
`tests/fixtures/markdown/use-tabs/` pins it.

### Escaping

Text is printed as written. Escapes are added in these places only:

- `*` / `_` runs inside emphasis
- a lone `===` / `---` word starting a line
- a text's last `\` ending a line or right before a closing marker (it would be a hard break, or escape the marker)
- a paragraph's first line that opens a block (`\- x`, `1\. x`; the rest of a paragraph a definition was split from)
- link destinations / titles (a reference label is never decoded or escaped, DIVERGENCES.md#reference-label-as-written)

`print/text.rs` pushes a text that none of them touch whole, without splitting it into words;
a new escape on text has to be excluded there too (a debug assertion compares it with the word-by-word path).

Emphasis marker normalization is verified before it is committed:
`print/pairing.rs` runs the parser's delimiter resolver on the printed text and falls back to the markers as written when the nodes would differ.
Plain text outside emphasis is never escaped and entities are never decoded;
that is what keeps `snake_case`, `:emoji:`, `{#id}` attributes and `<Comp @click="a * b">` intact for every dialect.

### Envelope

Source is normalized to `\n` before parsing (verbatim slices go straight into the IR), the configured line ending is re-emitted at print time,
a leading BOM is preserved.

Front matter (`---` / `+++`, `oxc_formatter_core::spec::parse_front_matter`) is blanked before parsing and printed by `envelope::write_front_matter` as CSS does:
its yaml formats through the session's dispatcher when there is one, anything else stays verbatim; a blank line separates it from the body.

A fenced code block with a language dispatches its content as a `VirtualDocument` (`print/code.rs`), its name as written (decoded), the dispatcher resolving it:
the child IR is wrapped in `embedded_root`, so its literal lines and the newlines in its texts keep the fence's column,
and the fence outnumbers the backtick runs of the printed content (printed once to count them when a text holds a backtick).
Embedded languages not formatted (`embeddedLanguageFormatting: off`, or no dispatcher), an unknown language or a failed parse keeps the block verbatim, as does a meta with line ranges (`apps/oxfmt/DIVERGENCES.md#line-ranged-code-block`).
Embedding is verified end to end by oxfmt's conformance (`conformance:prettier`, `markdown-mdn` in `conformance:live`, and `fixtures/xxx-in-md` recorded by `conformance:fixture`), not here.

## Dialects

Markdown grammars are open-ended (VitePress, Docusaurus, Pandoc, kramdown, Obsidian, ...), and the parser learns none of them:
a construct exists only when micromark / a Prettier extension parses it or GitHub renders it.
The formatter keeps the rest intact without grammar: no escaping of plain text (see "Escaping" above) and line shapes.

Line shapes (`line_shape::line_shape`): a paragraph line starting with `:::`, `<<<`, a component tag (`<Badge`, `<my-element`),
or `[!` as the first line of a blockquote keeps both its line boundaries and is never re-wrapped, under every `proseWrap`.
The list is fixed and shape-based, not per dialect; `preserve` (the default) keeps every line anyway,
so only `always` / `never` are affected. Add a shape only with a fixture in `tests/fixtures/markdown/prose-wrap/line-shapes.md`.

When a dialect construct breaks: never add its grammar to the parser; add a shape (with the fixture), or record it below as a limit.

Known limits (not handled, by decision):

- kramdown IAL lines (`{: .class}` gets a blank line before it)
- MDX ESM in `.md` (Docusaurus; `import` lines re-wrap)
- 4-space nested lists re-indented to 2 (`tabWidth: 4` keeps them)
- Pandoc simple / grid tables, Python-Markdown admonitions without a blank line before them

## MDX

`MarkdownVariant::Mdx` reads MDX v3 (`Constructs::mdx()`), printed by `print/mdx/`.
Prettier has v1 only, so the fixtures in `tests/fixtures/mdx/` are the reference for the MDX parts, and Markdown prints as in `.md`.

The logic only MDX has lives there. The Markdown printer calls it by name (`mdx::double_gap`, `mdx::collect_element`); for `.md`, these calls change nothing, or the caller asks `is_mdx` first.
Where only the grammar differs (no indented code, other line starts), the printer asks `context.constructs()`, not the variant.

- Tags are printed from the AST, JavaScript (expressions, ESM) by the dispatcher (`JsInMdx`), also under `embeddedLanguageFormatting: off`.
  This crate's tests have no dispatcher, so JavaScript is as written in them: `apps/oxfmt`'s `dispatcher.rs` tests it
- A JavaScript syntax error is the file's: where a `}` closes depends on JavaScript.
  What prints as written is parsed for that too, but for an ignored block and a link label or an image's text.
  Code that parses in the formatter's parens only (`{a) + (b}`) prints as written
- Between blocks, an expression goes over as many lines as it needs. In text, it is formatted if it is on one line before and after
- The lines of a template literal return to the container's column (`source.rs`), where MDX takes 2 more columns off them:
  in a container, the dispatched code has those 2. At the root, it is the source as it is
  - No embedded template in braces is formatted (`css`, `html`, ...): its formatter would lay lines out without those 2 columns. In an ESM block, it is
  - Known gap: in a footnote definition, a value's line of nothing but whitespace prints blank, as MDX takes no column of the container off it
- Imports are not sorted: a comment moved to the start of an ESM block would make a paragraph of it
- Tailwind classes are not sorted, in a tag or in JavaScript: `sortTailwindcss` is not for MDX.
  In a code block and in an embedded template of an ESM block (`css`, ...), they are, as in `.md` and `.js`
- JSX is no container to the parser: an element's children are indented, but never `mark_as_root`.
  They are not indented when one has to stay in the container's column (`needs_container_column`)
- Between elements, expressions and the paragraphs next to them, no blank line stays none, one or more become one.
  Any other block next to them is separated as in `.md`: a blank line, but none after an ignore comment or in a tight list item
- Where an expression or a tag with a value over several lines prints as written, so do the lines of the paragraph it is in.
  Its lines move with the first one, but for those that start inside a string or a template literal (`mdx/raw.rs`)
- There is no indented code: where Markdown keeps a block-start-looking line with 4 spaces, MDX needs a `\`
- What `import ` / `export ` starts at the left edge is ESM: a paragraph keeps a space before it

## Verification

```sh
cargo run -p oxc_formatter_markdown --example markdown_formatter [filename]
DUMP_IR=1 cargo run -p oxc_formatter_markdown --example markdown_formatter [filename]

# The oracle. Without `--no-config --no-editorconfig` the repo's `.editorconfig` changes the output
node apps/oxfmt/node_modules/prettier/bin/prettier.cjs --parser markdown --no-config --no-editorconfig [filename]
# Prettier's doc, when the output alone does not explain a layout
node -e 'const p=require("./apps/oxfmt/node_modules/prettier");p.__debug.printToDoc(require("fs").readFileSync(process.argv[1],"utf8"),{parser:"markdown"}).then(d=>p.__debug.formatDoc(d)).then(console.log)' [filename]
```

### Fuzzed invariants

`tests/invariants.rs` formats a deterministic token-soup corpus (the parser repo's differential generator) under every `proseWrap` and checks the fingerprint (`tests/fixtures/fingerprint.rs`) and idempotency.
It runs once for Markdown and once for MDX, whose documents with a syntax error are skipped.
The default corpus must fail exactly on `KNOWN_FAILURES`, any other failure is a regression (see the file for the known classes and the `MD_FUZZ_*` knobs).
