# Known divergences

Admission reasons and rules: see `crates/oxc_formatter_core/FORMATTER_POLICY.md` "Known divergences".
The differential run (`tasks/differential/fmt.ts` in `oxc-xml-parser`) classifies each of these as expected.

## multi-line-string-width

- Why: core printer behavior
- Pin: `tests/fixtures/xml/attributes.xml`, `attribute-values.xml`
- Conformance:
  - `externals/libxml2/SVG/flower2.xml`
  - `externals/libxml2/SVG/script.xml`
  - `externals/libxml2/SVG/style.xml`
  - `externals/libxml2/catalogs/whitex.xml`
  - `externals/libxml2/namespaces/reconcile/tests.xml`
  - `externals/libxml2/xsdtest/xsdtest.xml`

Prettier measures a string that holds a line break by all its lines, the core printer up to the first.
It shows where a comment, CDATA, a processing instruction or an attribute value spans lines:
a group that Prettier breaks for the total width may stay flat here, or the reverse.

## tab-width

- Why: core printer behavior (`oxc_formatter_core`'s FORMATTER_POLICY.md "Text width"; prettier/prettier#20381)
- Pin: `tests/fixtures/xml/tab-width.xml`
- Conformance:
  - `externals/libxml2/namespaces/reconcile/tests.xml`
  - `externals/libxml2/schemas/vdv-first0_0.xml`
  - `externals/libxml2/schemas/vdv-first1_0.xml`
  - `externals/libxml2/schemas/vdv-first2_0.xml`
  - `externals/libxml2/schemas/vdv-first3_0.xml`
  - `externals/libxml2/schemas/vdv-first4_0.xml`
  - `externals/libxml2/schemas/vdv-first4_1.xml`
  - `externals/libxml2/schemas/vdv-first4_2.xml`
  - `externals/libxml2/schemas/vdv-first5_0.xml`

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
- Conformance:
  - `externals/libxml2/VCM/21.xml`
  - `externals/libxml2/VCM/AttributeNmtokens.xml`
  - `externals/libxml2/VCM/v1.xml`
  - `externals/libxml2/VCM/v10.xml`
  - `externals/libxml2/VCM/v11.xml`
  - `externals/libxml2/VCM/v12.xml`
  - `externals/libxml2/VCM/v13.xml`
  - `externals/libxml2/VCM/v14.xml`
  - `externals/libxml2/VCM/v15.xml`
  - `externals/libxml2/VCM/v16.xml`
  - `externals/libxml2/VCM/v17.xml`
  - `externals/libxml2/VCM/v18.xml`
  - `externals/libxml2/VCM/v19.xml`
  - `externals/libxml2/VCM/v2.xml`
  - `externals/libxml2/VCM/v20.xml`
  - `externals/libxml2/VCM/v21.xml`
  - `externals/libxml2/VCM/v22.xml`
  - `externals/libxml2/VCM/v23.xml`
  - `externals/libxml2/VCM/v24.xml`
  - `externals/libxml2/VCM/v3.xml`
  - `externals/libxml2/VCM/v4.xml`
  - `externals/libxml2/VCM/v5.xml`
  - `externals/libxml2/VCM/v6.xml`
  - `externals/libxml2/VCM/v7.xml`
  - `externals/libxml2/VCM/v8.xml`
  - `externals/libxml2/VCM/v9.xml`
  - `externals/libxml2/XInclude/docs/docids.xml`
  - `externals/libxml2/XInclude/ents/ids.xml`
  - `externals/libxml2/bigentname.xml`
  - `externals/libxml2/boundaries1.xml`
  - `externals/libxml2/c14n/1-1-without-comments/example-3.xml`
  - `externals/libxml2/c14n/1-1-without-comments/example-4.xml`
  - `externals/libxml2/c14n/1-1-without-comments/example-5.xml`
  - `externals/libxml2/c14n/1-1-without-comments/example-7.xml`
  - `externals/libxml2/c14n/1-1-without-comments/example-8.xml`
  - `externals/libxml2/c14n/1-1-without-comments/xmlbase-c14n11spec-102.xml`
  - `externals/libxml2/c14n/1-1-without-comments/xmlbase-c14n11spec2-102.xml`
  - `externals/libxml2/c14n/exc-without-comments/test-0.xml`
  - `externals/libxml2/c14n/exc-without-comments/test-1.xml`
  - `externals/libxml2/c14n/with-comments/example-3.xml`
  - `externals/libxml2/c14n/with-comments/example-4.xml`
  - `externals/libxml2/c14n/with-comments/example-5.xml`
  - `externals/libxml2/c14n/with-comments/example-7.xml`
  - `externals/libxml2/c14n/without-comments/example-3.xml`
  - `externals/libxml2/c14n/without-comments/example-4.xml`
  - `externals/libxml2/c14n/without-comments/example-5.xml`
  - `externals/libxml2/c14n/without-comments/example-7.xml`
  - `externals/libxml2/c14n/without-comments/test-0.xml`
  - `externals/libxml2/c14n/without-comments/test-1.xml`
  - `externals/libxml2/c14n/without-comments/test-3.xml`
  - `externals/libxml2/comment6.xml`
  - `externals/libxml2/def-xml-attr.xml`
  - `externals/libxml2/defattr.xml`
  - `externals/libxml2/defattr2.xml`
  - `externals/libxml2/ent_738805.xml`
  - `externals/libxml2/entity-in-ns-uri.xml`
  - `externals/libxml2/eve.xml`
  - `externals/libxml2/intsubset.xml`
  - `externals/libxml2/intsubset2.xml`
  - `externals/libxml2/issue626.xml`
  - `externals/libxml2/issue643.xml`
  - `externals/libxml2/issue655.xml`
  - `externals/libxml2/recurse/good.xml`
  - `externals/libxml2/recurse/good_attr.xml`
  - `externals/libxml2/recurse/lol_classic.xml`
  - `externals/libxml2/recurse/lol_eg.xml`
  - `externals/libxml2/recurse/lol_ep.xml`
  - `externals/libxml2/recurse/lol_ig_attr.xml`
  - `externals/libxml2/recurse/lol_ig_content.xml`
  - `externals/libxml2/recurse/lol_long_name.xml`
  - `externals/libxml2/recurse/lol_long_value.xml`
  - `externals/libxml2/recurse/lol_param.xml`
  - `externals/libxml2/relaxng/OASIS/spectest.xml`
  - `externals/libxml2/relaxng/docbook_0.xml`
  - `externals/libxml2/relaxng/spec_0.xml`
  - `externals/libxml2/relaxng/tutor11_1_3.xml`
  - `externals/libxml2/valid/737840.xml`
  - `externals/libxml2/valid/781333.xml`
  - `externals/libxml2/valid/REC-xml-19980210.xml`
  - `externals/libxml2/valid/UTF16Entity.xml`
  - `externals/libxml2/valid/cond_sect1.xml`
  - `externals/libxml2/valid/dia.xml`
  - `externals/libxml2/valid/huge.xml`
  - `externals/libxml2/valid/id1.xml`
  - `externals/libxml2/valid/id2.xml`
  - `externals/libxml2/valid/id3.xml`
  - `externals/libxml2/valid/index.xml`
  - `externals/libxml2/valid/mixed_ns.xml`
  - `externals/libxml2/valid/ns.xml`
  - `externals/libxml2/valid/ns2.xml`
  - `externals/libxml2/valid/pe-in-text-decl.xml`
  - `externals/libxml2/valid/pe-latin1.xml`
  - `externals/libxml2/valid/rss.xml`
  - `externals/libxml2/valid/t10.xml`
  - `externals/libxml2/valid/t8.xml`
  - `externals/libxml2/valid/t8a.xml`
  - `externals/libxml2/valid/t9.xml`
  - `externals/libxml2/valid/t9a.xml`
  - `externals/libxml2/valid/xlink.xml`
  - `externals/libxml2/xmlid/id_err2.xml`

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
The libxml2 suite is full of them (entity and attribute-list tests), which is most of what it lists here.
`relaxng/OASIS/spectest.xml` is one too: the plugin overflows its stack on that large file, and reports the bracket given a larger one.

## non-ascii-names

- Why: parser (see `oxc-xml-parser` `DIVERGENCES.md` "Names")
- Pin: `tests/fixtures/xml/non-ascii-names.xml`
- Conformance:
  - `externals/libxml2/japancrlf.xml`
  - `externals/libxml2/valid/objednavka.xml`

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
- Conformance:
  - `externals/libxml2/c14n/1-1-without-comments/example-1.xml`
  - `externals/libxml2/c14n/with-comments/example-1.xml`
  - `externals/libxml2/c14n/without-comments/example-1.xml`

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
We read it to the first `?>` and print it as written. The libxml2 files that hit it are the C14N specification's examples.

## doctype-keyword-without-space

- Why: parser (see `oxc-xml-parser` `DIVERGENCES.md` "DOCTYPE without separating whitespace")
- Pin: `apps/oxfmt/conformance/fixtures/broken/doctype-keyword-without-space.xml`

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
