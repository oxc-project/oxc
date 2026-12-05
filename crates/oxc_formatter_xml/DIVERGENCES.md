# Known divergences

Admission reasons and rules: see `crates/oxc_formatter_core/FORMATTER_POLICY.md` "Known divergences".
The differential run (`tasks/differential/fmt.ts` in `oxc-xml-parser`) classifies each of these as expected.

## multi-line-string-width

- Why: core printer behavior
- Pin: `tests/fixtures/xml/attributes.xml`, `attribute-values.xml`

Prettier measures a string that holds a line break by all its lines, the core printer up to the first.
It shows where a comment, CDATA, a processing instruction or an attribute value spans lines:
a group that Prettier breaks for the total width may stay flat here, or the reverse.

## tab-width

- Why: core printer behavior

Prettier counts a tab in a string as 0 columns, the core printer as the indent width.
A line with a tab in its text can break at another place.

## embedded-languages

- Why: the host provides them

`<style>`, `<script>` and the elements named after a Prettier parser (`<babel>`, `<typescript>`, `<graphql>`, `<markdown>`, ...) go to the session's dispatcher.
CSS, JSON and YAML (the sibling crates) match the plugin; a language the host does not dispatch prints as written.

## hex-character-reference, greedy-processing-instruction

- Why: parser (see `oxc-xml-parser` `DIVERGENCES.md`)
- Pin: `tests/fixtures/xml/references.xml`, `kept.xml`, `processing-instructions-one-line.xml`, `references-boundaries.xml`

The parser reads what `@xml-tools/parser` mis-tokenizes (an `&#x` reference, a processing instruction that runs on in the plugin) as the XML spec does,
so the printed text differs for those inputs.

## sort-attributes-locale

- Why: no ICU in the crate

`xmlSortAttributesByKey` compares names with Prettier's `localeCompare`; this crate approximates ICU's root collation for ASCII.
Names with non-ASCII letters may sort differently.

## doctype-internal-subset

- Why: not formatted by the plugin

An internal subset (`<!DOCTYPE a [ ... ]>`) prints as written, as in the plugin; its indentation follows the source, not the options.
