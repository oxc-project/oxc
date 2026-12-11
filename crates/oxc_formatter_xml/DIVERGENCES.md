# Known divergences

Admission reasons and rules: see `crates/oxc_formatter_core/FORMATTER_POLICY.md` "Known divergences".
The differential run (`tasks/differential/fmt.ts` in `oxc-xml-parser`) classifies each of these as expected.

## multi-line-string-width

- Why: core printer behavior
- Pin: `tests/fixtures/xml/attributes.xml`, `attribute-values.xml`
- Conformance:
  - `externals/tei/Documents/GettingStarted/gstb-TechnicalBackground.xml`
  - `externals/tei/Documents/ODDintro/2013-version.xml`
  - `externals/tei/Documents/ODDintro/2020-version.xml`
  - `externals/tei/Documents/oldODDmanual/examples/macros.xml`
  - `externals/tei/Documents/oldODDmanual/index.xml`
  - `externals/tei/Documents/oldODDmanual/oddmanual.xml`
  - `externals/tei/Documents/pureODD/chainingTuto/justMetadata.xml`
  - `externals/tei/Documents/pureODD/howtoGenerate-fr.xml`
  - `externals/tei/Extensions/Lite/teilite.xml`
  - `externals/tei/P5/Source/Defunct/TEI.elementNames.xml`
  - `externals/tei/P5/Source/Defunct/data.language.xml`
  - `externals/tei/P5/Source/Guidelines/en/AI-AnalyticMechanisms.xml`
  - `externals/tei/P5/Source/Guidelines/en/DI-PrintDictionaries.xml`
  - `externals/tei/P5/Source/Guidelines/en/FS-FeatureStructures.xml`
  - `externals/tei/P5/Source/Guidelines/en/HD-Header.xml`
  - `externals/tei/P5/Source/Guidelines/en/ND-NamesDates.xml`
  - `externals/tei/P5/Source/Guidelines/en/NH-Non-hierarchical.xml`
  - `externals/tei/P5/Source/Guidelines/en/PH-PrimarySources.xml`
  - `externals/tei/P5/Source/Guidelines/en/SA-LinkingSegmentationAlignment.xml`
  - `externals/tei/P5/Source/Guidelines/en/SG-GentleIntroduction.xml`
  - `externals/tei/P5/Source/Guidelines/en/ST-Infrastructure.xml`
  - `externals/tei/P5/Source/Guidelines/en/TD-DocumentationElements.xml`
  - `externals/tei/P5/Source/Guidelines/en/USE.xml`
  - `externals/tei/P5/Source/Guidelines/en/WD-NonStandardCharacters.xml`
  - `externals/tei/P5/Source/Specs/attDef.xml`
  - `externals/tei/P5/Source/Specs/char.xml`
  - `externals/tei/P5/Source/Specs/egXML.xml`
  - `externals/tei/P5/Source/Specs/msDesc.xml`
  - `externals/tei/P5/Source/Specs/msIdentifier.xml`
  - `externals/tei/P5/Source/Specs/p.xml`
  - `externals/tei/P5/Source/Specs/specDesc.xml`
  - `externals/tei/P5/Source/Specs/vColl.xml`
  - `externals/tei/P5/Source/Specs/vMerge.xml`
  - `externals/tei/P5/Test/aphrodisias.xml`
  - `externals/tei/P5/Test/testall.xml`
  - `externals/tei/TEIC/newsfeed/old-atom-test-file.xml`

Prettier measures a string that holds a line break by all its lines, the core printer up to the first.
It shows where a comment, CDATA, a processing instruction or an attribute value spans lines:
a group that Prettier breaks for the total width may stay flat here, or the reverse.

## tab-width

- Why: core printer behavior (`oxc_formatter_core`'s FORMATTER_POLICY.md "Text width"; prettier/prettier#20381)
- Pin: `tests/fixtures/xml/tab-width.xml`
- Conformance:
  - `externals/tei/Documents/notatedMusic/notatedMusic.xml`
  - `externals/tei/Extensions/Lite/testlite-es.xml`
  - `externals/tei/Extensions/Lite/testlite.xml`
  - `externals/tei/P5/ReleaseNotes/readme-2.7.0.xml`
  - `externals/tei/P5/ReleaseNotes/readme-4.6.0.xml`
  - `externals/tei/P5/Source/Guidelines/en/AI-AnalyticMechanisms.xml`
  - `externals/tei/P5/Source/Guidelines/en/PrefatoryNote.xml`
  - `externals/tei/P5/Source/Guidelines/en/USE.xml`
  - `externals/tei/P5/Source/Guidelines/en/WD-NonStandardCharacters.xml`
  - `externals/tei/P5/Source/Specs/att.edition.xml`
  - `externals/tei/P5/Source/Specs/attDef.xml`
  - `externals/tei/P5/Source/Specs/msDesc.xml`
  - `externals/tei/P5/Source/Specs/msIdentifier.xml`
  - `externals/tei/P5/Source/Specs/p.xml`
  - `externals/tei/P5/Test/tei_lite.xml`
  - `externals/tei/P5/Test/testall.xml`
  - `externals/tei/P5/Test/testi18n.xml`
  - `externals/tei/P5/Test/testms.xml`
  - `externals/tei/P5/Test/testnames.xml`
  - `externals/tei/P5/Test/testplus.xml`
  - `externals/tei/P5/Test/testtite1.xml`
  - `externals/tei/TEIC/newsfeed/old-atom-test-file.xml`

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
- Conformance:
  - `externals/tei/P5/ReleaseNotes/readme-2.0.1.xml`
  - `externals/tei/P5/ReleaseNotes/readme-2.0.2.xml`
  - `externals/tei/P5/ReleaseNotes/readme-2.0.xml`
  - `externals/tei/P5/ReleaseNotes/readme-2.1.0.xml`
  - `externals/tei/P5/Source/Guidelines/en/DEPRECATIONS.xml`
  - `externals/tei/P5/Source/Guidelines/en/REF-ATTRIBUTES.xml`
  - `externals/tei/P5/Source/Guidelines/en/REF-CLASSES-ATTS.xml`
  - `externals/tei/P5/Source/Guidelines/en/REF-CLASSES-MODEL.xml`
  - `externals/tei/P5/Source/Guidelines/en/REF-ELEMENTS.xml`
  - `externals/tei/P5/Source/Guidelines/en/REF-MACROS.xml`
  - `externals/tei/P5/Source/guidelines-en.xml`
  - `externals/tei/P5/Source/guidelines-fr.xml`
  - `externals/tei/P5/Test/names-demo-en.xml`
  - `externals/tei/P5/Test/testcorpus.xml`
  - `externals/tei/P5/Test/testms.xml`
  - `externals/tei/P5/Test/testplace-nogml.xml`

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
  - `externals/tei/P5/Test/testbare.xml`
  - `externals/tei/P5/Test/testchinese.xml`
  - `externals/tei/P5/Test/testcorpus.xml`
  - `externals/tei/P5/Test/testdrama.xml`
  - `externals/tei/P5/Test/testglobals1.xml`
  - `externals/tei/P5/Test/testminimal.xml`
  - `externals/tei/P5/Test/testtite4.xml`
  - `externals/tei/P5/Test/testtite5.xml`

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
- Conformance:
  - `externals/tei/P5/Test/testi18n.xml`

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
  - `externals/tei/Documents/TCW/anyXMLproposal.xml`
  - `externals/tei/Documents/howtomakep5.xml`
  - `externals/tei/Documents/pureODD/howtoGenerate.xml`
  - `externals/tei/P5/Source/Defunct/data.temporal.iso.xml`
  - `externals/tei/P5/Source/Specs/anyElement.xml`
  - `externals/tei/P5/Source/Specs/att.notated.xml`
  - `externals/tei/P5/Source/Specs/att.performed.xml`
  - `externals/tei/P5/Source/Specs/att.written.xml`
  - `externals/tei/P5/Source/Specs/classes.xml`
  - `externals/tei/P5/Source/Specs/gap.xml`
  - `externals/tei/P5/Source/Specs/model.lexicalRefinement.xml`
  - `externals/tei/P5/Source/Specs/teidata.prefix.xml`
  - `externals/tei/TEIC/newsfeed/old-atom-test-file.xml`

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
