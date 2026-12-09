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

- Why: core printer behavior (`oxc_formatter_core`'s FORMATTER_POLICY.md "Text width"; prettier/prettier#20381)
- Pin: `tests/fixtures/xml/tab-width.xml`

```xml
<!-- input (print width 80; the indentation is tabs) -->
<a>
	<b>
		<c>
			<qualification>brought classical music to the Peanuts strip</qualification>
		</c>
	</b>
</a>

<!-- ours -->
<a>
	<b>
		<c>
			<qualification
      >brought classical music to the Peanuts strip</qualification>
		</c>
	</b>
</a>

<!-- prettier -->
<a>
	<b>
		<c>
			<qualification>brought classical music to the Peanuts strip</qualification>
		</c>
	</b>
</a>
```

Prettier counts a tab in a string as 0 columns, the core printer as the indent width.
A line with a tab in its text can break at another place: the line above is 75 columns to Prettier and 81 here.
Strict whitespace keeps the source's tab indentation as written, so tab-indented files reach this often.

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

- Why: parser (see `oxc-xml-parser` `DIVERGENCES.md` "Internal DTD subset")
- Pin: `tests/fixtures/xml/doctype-internal-subset.xml`, `doctype-empty-subset.xml`

```xml
<!-- input -->
<!DOCTYPE a [
  <!ELEMENT a ANY>
]>
<a/>

<!-- ours -->
<!DOCTYPE a [
  <!ELEMENT a ANY>
]>
<a />

<!-- prettier -->
unexpected character: ->[<- at offset: 12, skipped 1 characters. (1:13)
```

`@xml-tools/parser` has no token for `[` in a DOCTYPE, so the plugin fails on every internal subset, even an empty one.
We format it: the subset is one opaque span that prints as written, its indentation follows the source, not the options.

## non-ascii-names

- Why: parser (see `oxc-xml-parser` `DIVERGENCES.md` "Names")
- Pin: `tests/fixtures/xml/non-ascii-names.xml`

```xml
<!-- input -->
<日本 é="1"><é>ünï</é></日本>

<!-- ours -->
<日本 é="1"><é>ünï</é></日本>

<!-- prettier -->
unexpected character: ->日<- at offset: 1, skipped 2 characters. (1:2)
```

The plugin's lexer only starts a name with an ASCII letter, `_` or `:`, so an element, attribute or entity name in another script is an error there.
XML 1.0 allows them, and we parse and print them.

## line-breaks-in-markup

- Why: parser (see `oxc-xml-parser` `DIVERGENCES.md` "Line breaks in comments, CDATA sections and processing instructions")
- Pin: `tests/fixtures/xml/processing-instructions.xml`, `markup-line-breaks.xml`

```xml
<!-- input -->
<?xml-stylesheet href="doc.xsl"
   type="text/xsl" ?>
<a/>

<!-- ours -->
<?xml-stylesheet href="doc.xsl"
   type="text/xsl" ?>
<a />

<!-- prettier -->
unexpected character: ->?<- at offset: 1, skipped 1 characters. (1:2)
```

The plugin's processing instruction pattern is `<\?Name.*\?>`, and `.` does not match a line break, so an instruction that spans lines fails.
We read it to the first `?>` and print it as written.

## doctype-keyword-without-space

- Why: parser (see `oxc-xml-parser` `DIVERGENCES.md` "DOCTYPE without separating whitespace")

```xml
<!-- input -->
<!DOCTYPEdoc>
<doc/>

<!-- ours -->
Syntax error: unexpected declaration at 0..2

<!-- prettier -->
<!DOCTYPE doc>
<doc />
```

XML requires whitespace between `<!DOCTYPE` and the name. The plugin's lexer does not, and prints the name apart from the keyword.
We read `<!DOCTYPEdoc>` as a declaration that is none of the allowed ones and fail, so the input is left as written.
