# Coding agent guides for `crates/oxc_formatter_xml`

Follow @../oxc_formatter_core/FORMATTER_POLICY.md , this file holds only the xml-specific rules.
Known divergences live in DIVERGENCES.md.

## Overview

Formatter for XML, on `oxc_formatter_core`, whose output is what `prettier` with `@prettier/plugin-xml` 3.4.2 prints.
Parses with [`oxc-xml-parser`](https://github.com/oxc-project/oxc-xml-parser), which is span-faithful and loose as `@xml-tools/parser` 1.0.11 is.
Parse behavior and its own divergences are that repo's `AGENTS.md` / `DIVERGENCES.md`.

### Layout

- `src/format.rs`: entry points; BOM, CR / CRLF to LF (Prettier does it before parsing), diagnostics mapped back to the original offsets.
- `src/print/document.rs`: prolog, doctype, misc, root.
- `src/print/element.rs`: tag, attributes, layout selection.
- `src/print/content.rs`: an element's children, as the plugin's "fragments" (verbatim, preserve, ignore, single text).
- `src/print/text.rs`, `attribute.rs`: text re-flow; quoting, `xmlSortAttributesByKey`.
- `src/print/embed.rs`: `<style>`, `<script type="text/x">` and the element names the plugin maps to a parser; the body goes to the session's dispatcher.

### Plugin quirks reproduced on purpose

The plugin prints from token positions, not from a tree: blank lines come from the tokens' line numbers,
`<?xml ` carries its trailing whitespace character, a text that trims to nothing (a U+2028) still takes a line, and so on.
`content.rs` mirrors `printElementFragments` / `printElement`; read it against the plugin's `printer.js` when changing it.
The attribute order of `xmlSortAttributesByKey` replays V8's sort over the plugin's inconsistent comparator (`attribute.rs`).

### Core printer facts to design around

- Trailing whitespace is never trimmed, and consecutive hard lines merge: a blank line needs `empty_line()`.
- Text widths are measured to the first line break (Prettier sums all lines) and a tab as the indent width (Prettier: 0): both divergences below.

## Verification

- `cargo test -p oxc_formatter_xml`: fixtures in `tests/fixtures/xml/` (an `options.json` in a directory sets the option sets), snapshots, and the fingerprint (`tests/fixtures/fingerprint.rs`) a format must not change.
- The differential against the plugin is `tasks/differential/fmt.ts` in `oxc-xml-parser`:
  `FMT_BIN=<xml_formatter example> node fmt.ts [count seed [printerShapedCount]]`, over every option set; it needs the example built with a dispatcher for CSS, JSON and YAML (the example's).
