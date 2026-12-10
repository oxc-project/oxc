# externals/tei/P5/ReleaseNotes/readme-2.0.2.xml

## Option 2

`````json
{"printWidth":100,"xmlWhitespaceSensitivity":"ignore","xmlQuoteAttributes":"double","xmlSortAttributesByKey":true,"xmlSelfClosingSpace":false,"bracketSameLine":true,"singleAttributePerLine":true}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -99,11 +99,11 @@
             <item>
               The licensing conditions applicable to TEI products were changed
 (moving to a dual license model of CC-BY and BSD2 for most TEI
 outputs), and made more evident; the source code tree was
-tidied up, with all unused items being moved out; some old annoyances &#x2 014; notably the
+tidied up, with all unused items being moved out; some old annoyances &#x2014; notably the
               meaningless distinction between "mwa" and "opt" as
-properties of attributes &#x2 014; were
+properties of attributes &#x2014; were
 removed
             </item>
 
             <item>

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0"?>
<!--
  Copyright TEI Consortium.
  Dual-licensed under CC-by and BSD2 licences
  See the file COPYING.txt for details
  $Date$
  $Id$
-->
<TEI xmlns="http://www.tei-c.org/ns/1.0">
  <teiHeader>
    <fileDesc>
      <titleStmt>
        <title>P5 version 2.0.2 release notes</title>
      </titleStmt>
      <editionStmt>
        <edition>
          <date when="2012-02">February 2012</date>
        </edition>
      </editionStmt>
      <publicationStmt>
        <authority>The Text Encoding Initiative</authority>
      </publicationStmt>
      <sourceDesc>
        <p>created retrospectively from svn ChangeLog</p>
      </sourceDesc>
    </fileDesc>
  </teiHeader>
  <text>
    <body>
      <p>
        The 2.0.2 release is a minor release fixing a number of bugs pointed 
         out with the 2.0.0 and 2.0.1 releases. However, since 2.0.0 was such a large 
         release, its release notes are copied below.
      </p>

      <p>
        Most changes in 2.0.2 are fixes for typographical errors and re-drafting 
        of text for the purpose of enhancing clarity, but there is one slightly more 
        substantive change:
      </p>

      <list rend="numbered">
        <item>
          <gi>geo</gi>
          has been added to the class
          <name type="class">att.declaring</name>
          .
        </item>
      </list>

      <div>
        <head>2.0.0 Release Notes</head>
        <p>
          This is a major new release of the P5 Guidelines, which
      introduces some significant new material as well as implementing
      an unusually large set of other changes and error
      corrections. Since the last release in March 2011, members of
      the TEI community have proposed over 60 feature requests and
      reported about the same number of errors; dealing with these has
      kept the TEI Council busy, and most of these tickets have now
      been closed. Discussion of each modification and each action
      taken is available on the relevant Sourceforge ticket, which is
      also referenced in the change log, as usual.
        </p>

        <p>
          We mention here just a few of the more notable changes carried out
for this release:
          <list rend="numbered">
            <item>
              Several new elements have been introduced to facilitate
	a more "document-focussed" (as opposed to "text-focussed") way
	of working, following extensive work within the
              <ref target="http://wiki.tei-c.org/index.php/Genetic_Editions">
                TEI
	Special Interest Group on Genetic Editing
              </ref>
              and
	elsewhere. A new
              <gi>sourceDoc</gi>
              element can now be used to
	organize digital images of a source document in much the same
	way as the existing
              <gi>facsimile</gi>
              , but with the added
	ability to embed detailed source transcriptions of the source
	within the same structure. A number of other elements have
	been added or modified to support the detailed encoding of
	transcriptions of individual documents, and a mechanism has
	been defined for the encoder to represent the evolution of a
	text through various writing stages. The existing chapter on
              <title>Physical Transcription</title>
              has been exhaustively
	revised to cater for these revisions which will, it is hoped,
	go some way to improve the support offered by the TEI scheme
	for documentary and genetic editing.
            </item>

            <item>
              The licensing conditions applicable to TEI products were changed
(moving to a dual license model of CC-BY and BSD2 for most TEI
outputs), and made more evident; the source code tree was
tidied up, with all unused items being moved out; some old annoyances &#x2014; notably the
              meaningless distinction between "mwa" and "opt" as
properties of attributes &#x2014; were
removed
            </item>

            <item>
              Following extensive work by the
              <ref target="https://wiki.tei-c.org/index.php/SIG:Music">
                Special Interest Group in
Music
              </ref>
              , a new
              <gi>notatedMusic</gi>
              element was added to support
representation of musical notation within texts in a way compatible
with the existing Music Encoding Initiative and MusicXML standards.
            </item>

            <item>
              A number of minor changes were made to make it possible to
represent dates, and normalised dates, using non-Julian calendar
systems; a new attribute class was defined to facilitate provision of
sort keys.
            </item>

            <item>
              Several modifications were made to enhance the representation of
more carefully structured or richer bibliographic entries, notably the
ability to nest one
              <gi>bibl</gi>
              within another, and the ability to
specify a work's language.
            </item>

            <item>
              All examples were revised to drastically reduce the amount of
unnecessarily divergent and encoding practices (such as the values used for
the @rend attribute, or for language identifier codes)
            </item>

            <item>
              The content models of some elements were relaxed as part of
ongoing work to align encoding by the Text Creation Partnership to TEI
P5, to permit (for example) stage directions within verse, or verse
within headings.
            </item>

            <item>
              The content model of the
              <gi>subst</gi>
              element was revised in
line with what we believe to be good practice for this element (the
only legal contents of
              <gi>subst</gi>
              are now
              <gi>del</gi>
              ,
              <gi>add</gi>
              ). At the same time, a new element
              <gi>substJoin</gi>
              element has been added to deal with more complex situations. It is
regretted that this may result in some existing documents becoming
invalid under the new schema.
            </item>

            <item>
              A new
              <gi>spGrp</gi>
              (group of speeches) element has been added
to represent floating div-like sequences of speeches which function as a
single unit, for example  "numbers"  within the script of a musical or opera.
            </item>
          </list>
        </p>

        <p>
          As far as possible, and in line with stated
policy,  none of the changes made at this release should 
invalidate existing documents. Rather than simply removing features or practices
which are now considered erroneous, care has been taken to indicate
that such features are
          <soCalled>deprecated</soCalled>
          and may be
removed at a subsequent release. Work is ongoing on how exactly to
formalise this policy.
        </p>
      </div>
    </body>
  </text>
</TEI>

`````

### Expected (prettier)

`````xml
<?xml version="1.0"?>
<!--
  Copyright TEI Consortium.
  Dual-licensed under CC-by and BSD2 licences
  See the file COPYING.txt for details
  $Date$
  $Id$
-->
<TEI xmlns="http://www.tei-c.org/ns/1.0">
  <teiHeader>
    <fileDesc>
      <titleStmt>
        <title>P5 version 2.0.2 release notes</title>
      </titleStmt>
      <editionStmt>
        <edition>
          <date when="2012-02">February 2012</date>
        </edition>
      </editionStmt>
      <publicationStmt>
        <authority>The Text Encoding Initiative</authority>
      </publicationStmt>
      <sourceDesc>
        <p>created retrospectively from svn ChangeLog</p>
      </sourceDesc>
    </fileDesc>
  </teiHeader>
  <text>
    <body>
      <p>
        The 2.0.2 release is a minor release fixing a number of bugs pointed 
         out with the 2.0.0 and 2.0.1 releases. However, since 2.0.0 was such a large 
         release, its release notes are copied below.
      </p>

      <p>
        Most changes in 2.0.2 are fixes for typographical errors and re-drafting 
        of text for the purpose of enhancing clarity, but there is one slightly more 
        substantive change:
      </p>

      <list rend="numbered">
        <item>
          <gi>geo</gi>
          has been added to the class
          <name type="class">att.declaring</name>
          .
        </item>
      </list>

      <div>
        <head>2.0.0 Release Notes</head>
        <p>
          This is a major new release of the P5 Guidelines, which
      introduces some significant new material as well as implementing
      an unusually large set of other changes and error
      corrections. Since the last release in March 2011, members of
      the TEI community have proposed over 60 feature requests and
      reported about the same number of errors; dealing with these has
      kept the TEI Council busy, and most of these tickets have now
      been closed. Discussion of each modification and each action
      taken is available on the relevant Sourceforge ticket, which is
      also referenced in the change log, as usual.
        </p>

        <p>
          We mention here just a few of the more notable changes carried out
for this release:
          <list rend="numbered">
            <item>
              Several new elements have been introduced to facilitate
	a more "document-focussed" (as opposed to "text-focussed") way
	of working, following extensive work within the
              <ref target="http://wiki.tei-c.org/index.php/Genetic_Editions">
                TEI
	Special Interest Group on Genetic Editing
              </ref>
              and
	elsewhere. A new
              <gi>sourceDoc</gi>
              element can now be used to
	organize digital images of a source document in much the same
	way as the existing
              <gi>facsimile</gi>
              , but with the added
	ability to embed detailed source transcriptions of the source
	within the same structure. A number of other elements have
	been added or modified to support the detailed encoding of
	transcriptions of individual documents, and a mechanism has
	been defined for the encoder to represent the evolution of a
	text through various writing stages. The existing chapter on
              <title>Physical Transcription</title>
              has been exhaustively
	revised to cater for these revisions which will, it is hoped,
	go some way to improve the support offered by the TEI scheme
	for documentary and genetic editing.
            </item>

            <item>
              The licensing conditions applicable to TEI products were changed
(moving to a dual license model of CC-BY and BSD2 for most TEI
outputs), and made more evident; the source code tree was
tidied up, with all unused items being moved out; some old annoyances &#x2 014; notably the
              meaningless distinction between "mwa" and "opt" as
properties of attributes &#x2 014; were
removed
            </item>

            <item>
              Following extensive work by the
              <ref target="https://wiki.tei-c.org/index.php/SIG:Music">
                Special Interest Group in
Music
              </ref>
              , a new
              <gi>notatedMusic</gi>
              element was added to support
representation of musical notation within texts in a way compatible
with the existing Music Encoding Initiative and MusicXML standards.
            </item>

            <item>
              A number of minor changes were made to make it possible to
represent dates, and normalised dates, using non-Julian calendar
systems; a new attribute class was defined to facilitate provision of
sort keys.
            </item>

            <item>
              Several modifications were made to enhance the representation of
more carefully structured or richer bibliographic entries, notably the
ability to nest one
              <gi>bibl</gi>
              within another, and the ability to
specify a work's language.
            </item>

            <item>
              All examples were revised to drastically reduce the amount of
unnecessarily divergent and encoding practices (such as the values used for
the @rend attribute, or for language identifier codes)
            </item>

            <item>
              The content models of some elements were relaxed as part of
ongoing work to align encoding by the Text Creation Partnership to TEI
P5, to permit (for example) stage directions within verse, or verse
within headings.
            </item>

            <item>
              The content model of the
              <gi>subst</gi>
              element was revised in
line with what we believe to be good practice for this element (the
only legal contents of
              <gi>subst</gi>
              are now
              <gi>del</gi>
              ,
              <gi>add</gi>
              ). At the same time, a new element
              <gi>substJoin</gi>
              element has been added to deal with more complex situations. It is
regretted that this may result in some existing documents becoming
invalid under the new schema.
            </item>

            <item>
              A new
              <gi>spGrp</gi>
              (group of speeches) element has been added
to represent floating div-like sequences of speeches which function as a
single unit, for example  "numbers"  within the script of a musical or opera.
            </item>
          </list>
        </p>

        <p>
          As far as possible, and in line with stated
policy,  none of the changes made at this release should 
invalidate existing documents. Rather than simply removing features or practices
which are now considered erroneous, care has been taken to indicate
that such features are
          <soCalled>deprecated</soCalled>
          and may be
removed at a subsequent release. Work is ongoing on how exactly to
formalise this policy.
        </p>
      </div>
    </body>
  </text>
</TEI>

`````
