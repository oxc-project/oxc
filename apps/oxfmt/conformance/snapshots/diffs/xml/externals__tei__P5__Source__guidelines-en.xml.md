# externals/tei/P5/Source/guidelines-en.xml

## Option 2

`````json
{"printWidth":100,"xmlWhitespaceSensitivity":"ignore","xmlQuoteAttributes":"double","xmlSortAttributesByKey":true,"xmlSelfClosingSpace":false,"bracketSameLine":true,"singleAttributePerLine":true}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -22,9 +22,11 @@
         <edition>
           P5
           <?insert version?>
           . Last updated on
-          <?insert date?>, revision <?insert revision?>
+          <?insert date?>
+          , revision
+          <?insert revision?>
         </edition>
       </editionStmt>
       <publicationStmt>
         <distributor>TEI Consortium</distributor>

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" encoding="UTF-8"?>
<!--
Copyright TEI Consortium. 
Licensed under the GNU General Public License. 
See the file COPYING for details.
$Date$
$Id$
-->
<TEI
  xmlns="http://www.tei-c.org/ns/1.0"
  xmlns:rng="http://relaxng.org/ns/structure/1.0"
  xmlns:sch="http://purl.oclc.org/dsdl/schematron"
  xml:lang="en"
  rend="book"
  version="5.0">
  <teiHeader>
    <fileDesc>
      <titleStmt>
        <title>The TEI Guidelines</title>
      </titleStmt>
      <editionStmt>
        <edition>
          P5
          <?insert version?>
          . Last updated on
          <?insert date?>
          , revision
          <?insert revision?>
        </edition>
      </editionStmt>
      <publicationStmt>
        <distributor>TEI Consortium</distributor>
        <availability status="restricted">
          <licence target="http://creativecommons.org/licenses/by/3.0/">
            Distributed under a Creative Commons Attribution 3.0 Unported License.
          </licence>
          <licence target="http://www.opensource.org/licenses/BSD-2-Clause">
            <p>
              Copyright
              <?insert year?>
              TEI Consortium.
            </p>
            <p>All rights reserved.</p>
            <p>
              Redistribution and use in source and binary forms, with
            or without modification, are permitted provided that the
            following conditions are met:
            </p>
            <list>
              <item>
                Redistributions of source code must retain the
              above copyright notice, this list of conditions and the
              following disclaimer.
              </item>
              <item>
                Redistributions in binary form must reproduce the
              above copyright notice, this list of conditions and the
              following disclaimer in the documentation and/or other
              materials provided with the distribution.
              </item>
            </list>
            <p>
              This software is provided by the copyright holders and
            contributors "as is" and any express or implied
            warranties, including, but not limited to, the implied
            warranties of merchantability and fitness for a particular
            purpose are disclaimed. In no event shall the copyright
            holder or contributors be liable for any direct, indirect,
            incidental, special, exemplary, or consequential damages
            (including, but not limited to, procurement of substitute
            goods or services; loss of use, data, or profits; or
            business interruption) however caused and on any theory of
            liability, whether in contract, strict liability, or tort
            (including negligence or otherwise) arising in any way out
            of the use of this software, even if advised of the
            possibility of such damage.
            </p>
          </licence>
          <p>
            TEI material can be licensed differently depending on the
          use you intend to make of it. Hence it is made available
          under both the CC+BY and BSD-2 licences. The CC+BY licence
          is generally appropriate for usages which treat TEI content
          as data or documentation. The BSD-2 licence is generally
          appropriate for usage of TEI content in a software
          environment. For further information or clarification,
          please contact the
            <ref target="mailto:info@tei-c.org">
              TEI
          Consortium
            </ref>
            .
          </p>
        </availability>
      </publicationStmt>
      <sourceDesc>
        <p>
          A long history from P2 onwards. See further
          <ptr target="#PREFS"/>
        </p>
      </sourceDesc>
    </fileDesc>
    <encodingDesc>
      <constraintDecl
        xml:lang="en"
        scheme="schematron">
        <sch:ns
          prefix="tei"
          uri="http://www.tei-c.org/ns/1.0"/>
        <sch:ns
          prefix="xs"
          uri="http://www.w3.org/2001/XMLSchema"/>
        <sch:ns
          prefix="rng"
          uri="http://relaxng.org/ns/structure/1.0"/>
        <sch:ns
          prefix="rna"
          uri="http://relaxng.org/ns/compatibility/annotations/1.0"/>
        <sch:ns
          prefix="sch"
          uri="http://purl.oclc.org/dsdl/schematron"/>
        <sch:ns
          prefix="sch1x"
          uri="http://www.ascc.net/xml/schematron"/>
      </constraintDecl>
    </encodingDesc>
    <revisionDesc>
      <change>
        <date>$Date$.</date>
        <name>$Id$</name>
        $Id$
      </change>
    </revisionDesc>
  </teiHeader>
  <text>
    <front xml:id="FM">
      <titlePage>
        <docAuthor>The TEI Consortium</docAuthor>
        <docTitle n="TEI P5 ">
          <titlePart>
            <title type="sub">TEI P5:</title>
          </titlePart>
          <titlePart>
            <title type="main">Guidelines for Electronic Text Encoding and Interchange</title>
          </titlePart>
        </docTitle>
        <byline rend="large">by the TEI Consortium</byline>
        <note place="inline">
          Originally edited by C.M. Sperberg-McQueen and
        Lou Burnard for the ACH-ALLC-ACL Text Encoding Initiative
        </note>
        <note
          place="inline"
          rend="large">
          Now entirely revised and expanded under the
        supervision of the Technical Council of the TEI Consortium
        </note>
        <docImprint>
          <publisher>Text Encoding Initiative Consortium</publisher>
        </docImprint>
        <docDate>
          <?insert year?>
        </docDate>
      </titlePage>
      <divGen type="toc"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/TitlePageVerso.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/Dedication.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/FM1-IntroductoryNote.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/AB-About.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/SG-GentleIntroduction.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/CH-LanguagesCharacterSets.xml"/>
    </front>
    <body>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/ST-Infrastructure.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/HD-Header.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/CO-CoreElements.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/DS-DefaultTextStructure.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/WD-NonStandardCharacters.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/VE-Verse.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/DR-PerformanceTexts.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/TS-TranscriptionsofSpeech.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/CMC-ComputerMediatedCommunication.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/DI-PrintDictionaries.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/MS-ManuscriptDescription.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/PH-PrimarySources.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/TC-CriticalApparatus.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/ND-NamesDates.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/FT-TablesFormulaeGraphics.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/CC-LanguageCorpora.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/SA-LinkingSegmentationAlignment.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/AI-AnalyticMechanisms.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/FS-FeatureStructures.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/GD-GraphsNetworksTrees.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/NH-Non-hierarchical.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/CE-CertaintyResponsibility.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/TD-DocumentationElements.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/USE.xml"/>
    </body>
    <back>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/REF-CLASSES-MODEL.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/REF-CLASSES-ATTS.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/REF-ELEMENTS.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/REF-ATTRIBUTES.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/REF-MACROS.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/BIB-Bibliography.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/DEPRECATIONS.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/PrefatoryNote.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/COL-Colophon.xml"/>
    </back>
  </text>
</TEI>

`````

### Expected (prettier)

`````xml
<?xml version="1.0" encoding="UTF-8"?>
<!--
Copyright TEI Consortium. 
Licensed under the GNU General Public License. 
See the file COPYING for details.
$Date$
$Id$
-->
<TEI
  xmlns="http://www.tei-c.org/ns/1.0"
  xmlns:rng="http://relaxng.org/ns/structure/1.0"
  xmlns:sch="http://purl.oclc.org/dsdl/schematron"
  xml:lang="en"
  rend="book"
  version="5.0">
  <teiHeader>
    <fileDesc>
      <titleStmt>
        <title>The TEI Guidelines</title>
      </titleStmt>
      <editionStmt>
        <edition>
          P5
          <?insert version?>
          . Last updated on
          <?insert date?>, revision <?insert revision?>
        </edition>
      </editionStmt>
      <publicationStmt>
        <distributor>TEI Consortium</distributor>
        <availability status="restricted">
          <licence target="http://creativecommons.org/licenses/by/3.0/">
            Distributed under a Creative Commons Attribution 3.0 Unported License.
          </licence>
          <licence target="http://www.opensource.org/licenses/BSD-2-Clause">
            <p>
              Copyright
              <?insert year?>
              TEI Consortium.
            </p>
            <p>All rights reserved.</p>
            <p>
              Redistribution and use in source and binary forms, with
            or without modification, are permitted provided that the
            following conditions are met:
            </p>
            <list>
              <item>
                Redistributions of source code must retain the
              above copyright notice, this list of conditions and the
              following disclaimer.
              </item>
              <item>
                Redistributions in binary form must reproduce the
              above copyright notice, this list of conditions and the
              following disclaimer in the documentation and/or other
              materials provided with the distribution.
              </item>
            </list>
            <p>
              This software is provided by the copyright holders and
            contributors "as is" and any express or implied
            warranties, including, but not limited to, the implied
            warranties of merchantability and fitness for a particular
            purpose are disclaimed. In no event shall the copyright
            holder or contributors be liable for any direct, indirect,
            incidental, special, exemplary, or consequential damages
            (including, but not limited to, procurement of substitute
            goods or services; loss of use, data, or profits; or
            business interruption) however caused and on any theory of
            liability, whether in contract, strict liability, or tort
            (including negligence or otherwise) arising in any way out
            of the use of this software, even if advised of the
            possibility of such damage.
            </p>
          </licence>
          <p>
            TEI material can be licensed differently depending on the
          use you intend to make of it. Hence it is made available
          under both the CC+BY and BSD-2 licences. The CC+BY licence
          is generally appropriate for usages which treat TEI content
          as data or documentation. The BSD-2 licence is generally
          appropriate for usage of TEI content in a software
          environment. For further information or clarification,
          please contact the
            <ref target="mailto:info@tei-c.org">
              TEI
          Consortium
            </ref>
            .
          </p>
        </availability>
      </publicationStmt>
      <sourceDesc>
        <p>
          A long history from P2 onwards. See further
          <ptr target="#PREFS"/>
        </p>
      </sourceDesc>
    </fileDesc>
    <encodingDesc>
      <constraintDecl
        xml:lang="en"
        scheme="schematron">
        <sch:ns
          prefix="tei"
          uri="http://www.tei-c.org/ns/1.0"/>
        <sch:ns
          prefix="xs"
          uri="http://www.w3.org/2001/XMLSchema"/>
        <sch:ns
          prefix="rng"
          uri="http://relaxng.org/ns/structure/1.0"/>
        <sch:ns
          prefix="rna"
          uri="http://relaxng.org/ns/compatibility/annotations/1.0"/>
        <sch:ns
          prefix="sch"
          uri="http://purl.oclc.org/dsdl/schematron"/>
        <sch:ns
          prefix="sch1x"
          uri="http://www.ascc.net/xml/schematron"/>
      </constraintDecl>
    </encodingDesc>
    <revisionDesc>
      <change>
        <date>$Date$.</date>
        <name>$Id$</name>
        $Id$
      </change>
    </revisionDesc>
  </teiHeader>
  <text>
    <front xml:id="FM">
      <titlePage>
        <docAuthor>The TEI Consortium</docAuthor>
        <docTitle n="TEI P5 ">
          <titlePart>
            <title type="sub">TEI P5:</title>
          </titlePart>
          <titlePart>
            <title type="main">Guidelines for Electronic Text Encoding and Interchange</title>
          </titlePart>
        </docTitle>
        <byline rend="large">by the TEI Consortium</byline>
        <note place="inline">
          Originally edited by C.M. Sperberg-McQueen and
        Lou Burnard for the ACH-ALLC-ACL Text Encoding Initiative
        </note>
        <note
          place="inline"
          rend="large">
          Now entirely revised and expanded under the
        supervision of the Technical Council of the TEI Consortium
        </note>
        <docImprint>
          <publisher>Text Encoding Initiative Consortium</publisher>
        </docImprint>
        <docDate>
          <?insert year?>
        </docDate>
      </titlePage>
      <divGen type="toc"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/TitlePageVerso.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/Dedication.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/FM1-IntroductoryNote.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/AB-About.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/SG-GentleIntroduction.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/CH-LanguagesCharacterSets.xml"/>
    </front>
    <body>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/ST-Infrastructure.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/HD-Header.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/CO-CoreElements.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/DS-DefaultTextStructure.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/WD-NonStandardCharacters.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/VE-Verse.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/DR-PerformanceTexts.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/TS-TranscriptionsofSpeech.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/CMC-ComputerMediatedCommunication.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/DI-PrintDictionaries.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/MS-ManuscriptDescription.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/PH-PrimarySources.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/TC-CriticalApparatus.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/ND-NamesDates.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/FT-TablesFormulaeGraphics.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/CC-LanguageCorpora.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/SA-LinkingSegmentationAlignment.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/AI-AnalyticMechanisms.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/FS-FeatureStructures.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/GD-GraphsNetworksTrees.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/NH-Non-hierarchical.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/CE-CertaintyResponsibility.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/TD-DocumentationElements.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/USE.xml"/>
    </body>
    <back>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/REF-CLASSES-MODEL.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/REF-CLASSES-ATTS.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/REF-ELEMENTS.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/REF-ATTRIBUTES.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/REF-MACROS.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/BIB-Bibliography.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/DEPRECATIONS.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/PrefatoryNote.xml"/>
      <include
        xmlns="http://www.w3.org/2001/XInclude"
        href="Guidelines/en/COL-Colophon.xml"/>
    </back>
  </text>
</TEI>

`````
