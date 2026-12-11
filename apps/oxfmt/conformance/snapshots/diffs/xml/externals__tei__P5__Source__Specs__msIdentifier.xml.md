# externals/tei/P5/Source/Specs/msIdentifier.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -71,13 +71,11 @@
   </content>
   <constraintSpec scheme="schematron" ident="msId_minimal" xml:lang="en">
     <constraint>
       <sch:rule context="tei:msIdentifier">
-        <sch:report
-          test="not( parent::tei:msPart )
+        <sch:report test="not( parent::tei:msPart )
                           and
-                          ( child::*[1]/self::idno  or  child::*[1]/self::altIdentifier  or  normalize-space(.) eq '')"
-        >An &lt;msIdentifier> must contain either a &lt;repository> or &lt;location>.</sch:report>
+                          ( child::*[1]/self::idno  or  child::*[1]/self::altIdentifier  or  normalize-space(.) eq '')">An &lt;msIdentifier> must contain either a &lt;repository> or &lt;location>.</sch:report>
       </sch:rule>
     </constraint>
   </constraintSpec>
   <exemplum xml:lang="en">

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" encoding="UTF-8" ?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<elementSpec
  xmlns="http://www.tei-c.org/ns/1.0"
  xmlns:sch="http://purl.oclc.org/dsdl/schematron"
  module="msdescription"
  xml:id="MSIDENTIFIER"
  ident="msIdentifier"
>
  <gloss versionDate="2007-07-04" xml:lang="en">manuscript identifier</gloss>
  <gloss versionDate="2007-12-20" xml:lang="ko">원고 확인소</gloss>
  <gloss versionDate="2007-05-02" xml:lang="zh-TW" />
  <gloss
    versionDate="2008-04-06"
    xml:lang="es"
  >identificador del manuscrito</gloss>
  <gloss versionDate="2007-06-12" xml:lang="fr">identifiant du manuscrit</gloss>
  <gloss
    versionDate="2007-11-06"
    xml:lang="it"
  >identificatore del manoscritto</gloss>
  <desc
    versionDate="2019-01-17"
    xml:lang="en"
    xml:id="msidentifier.desc"
  >contains the information required to identify the manuscript or similar object being described.</desc>
  <desc
    versionDate="2007-12-20"
    xml:lang="ko"
  >기술되고 있는 원고를 식별하기 위해 필요한 정보를 포함한다.</desc>
  <desc
    versionDate="2007-05-02"
    xml:lang="zh-TW"
  >包含識別敘述中的手稿所需要的資訊。</desc>
  <desc
    versionDate="2008-04-05"
    xml:lang="ja"
  >解説されている手書き資料を特定するために必要な情報を示す。</desc>
  <desc
    versionDate="2007-06-12"
    xml:lang="fr"
  >contient les informations requises pour identifier le manuscrit en cours de description.</desc>
  <desc
    versionDate="2007-05-04"
    xml:lang="es"
  >contiene la información necesaria para identificar el manuscrito que se examina.</desc>
  <desc
    versionDate="2007-01-21"
    xml:lang="it"
  >contiene l'informazione necessaria a identificare il manoscritto esaminato.</desc>
  <classes>
    <memberOf key="att.global" />
    <memberOf key="model.biblPart" />
  </classes>
  <content>
    <sequence>
      <sequence>
        <classRef key="model.placeNamePart" expand="sequenceOptional" />        
        <elementRef key="institution" minOccurs="0" />
        <elementRef key="repository" minOccurs="0" />
        <elementRef key="collection" minOccurs="0" maxOccurs="unbounded" />
        <elementRef key="idno" minOccurs="0" maxOccurs="unbounded" />
      </sequence>
      <alternate minOccurs="0" maxOccurs="unbounded">
        <elementRef key="msName" />
        <elementRef key="objectName" />
        <elementRef key="altIdentifier" />
      </alternate>
    </sequence>
  </content>
  <constraintSpec scheme="schematron" ident="msId_minimal" xml:lang="en">
    <constraint>
      <sch:rule context="tei:msIdentifier">
        <sch:report test="not( parent::tei:msPart )
                          and
                          ( child::*[1]/self::idno  or  child::*[1]/self::altIdentifier  or  normalize-space(.) eq '')">An &lt;msIdentifier> must contain either a &lt;repository> or &lt;location>.</sch:report>
      </sch:rule>
    </constraint>
  </constraintSpec>
  <exemplum xml:lang="en">
    <egXML
      xmlns="http://www.tei-c.org/ns/Examples"
      xml:id="MSIDENTIFIER-egXML-ie"
    >
      <msIdentifier>
        <settlement>San Marino</settlement>
        <repository>Huntington Library</repository>
        <idno>MS.El.26.C.9</idno>
      </msIdentifier>
    </egXML>
  </exemplum>
  <exemplum versionDate="2008-04-06" xml:lang="fr">
    <egXML
      xmlns="http://www.tei-c.org/ns/Examples"
      xml:id="MSIDENTIFIER-egXML-og"
      source="#fr-ex-BnF-Reliures"
    >
      <msIdentifier>
        <country>France</country>
        <settlement>Paris</settlement>
        <repository
          xml:lang="fr"
        >Bibliothèque nationale de France. Réserve des livres rares&gt;</repository>
        <idno>B- 73</idno>
        <!-- dans le cas des recueils : cote uniquement sans les sous-cotes -->
        <altIdentifier>
          <idno>B-121</idno>
          <note
          > Cote de la bibliothèque royale au XVIIIe siècle (inscrite à l'encre, sur la
              doublure de tabis).</note>
        </altIdentifier>
        <altIdentifier>
          <idno>Double de B. 274. A (Réserve)</idno>
          <note
          >Cote inscrite face à la page de titre, en remplacement de la cote "1541",
            barrée</note>
        </altIdentifier>
      </msIdentifier>
    </egXML>
  </exemplum>
  <exemplum xml:lang="zh-TW">
    <egXML
      xmlns="http://www.tei-c.org/ns/Examples"
      xml:id="MSIDENTIFIER-egXML-oz"
    >
      <msIdentifier>
        <settlement>台北</settlement>
        <repository>故宮博物院</repository>
        <idno>MS.El.26.C.9</idno>
      </msIdentifier>
    </egXML>
  </exemplum>
  <listRef>
    <ptr target="#msid" />
  </listRef>
</elementSpec>

`````

### Expected (prettier)

`````xml
<?xml version="1.0" encoding="UTF-8" ?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<elementSpec
  xmlns="http://www.tei-c.org/ns/1.0"
  xmlns:sch="http://purl.oclc.org/dsdl/schematron"
  module="msdescription"
  xml:id="MSIDENTIFIER"
  ident="msIdentifier"
>
  <gloss versionDate="2007-07-04" xml:lang="en">manuscript identifier</gloss>
  <gloss versionDate="2007-12-20" xml:lang="ko">원고 확인소</gloss>
  <gloss versionDate="2007-05-02" xml:lang="zh-TW" />
  <gloss
    versionDate="2008-04-06"
    xml:lang="es"
  >identificador del manuscrito</gloss>
  <gloss versionDate="2007-06-12" xml:lang="fr">identifiant du manuscrit</gloss>
  <gloss
    versionDate="2007-11-06"
    xml:lang="it"
  >identificatore del manoscritto</gloss>
  <desc
    versionDate="2019-01-17"
    xml:lang="en"
    xml:id="msidentifier.desc"
  >contains the information required to identify the manuscript or similar object being described.</desc>
  <desc
    versionDate="2007-12-20"
    xml:lang="ko"
  >기술되고 있는 원고를 식별하기 위해 필요한 정보를 포함한다.</desc>
  <desc
    versionDate="2007-05-02"
    xml:lang="zh-TW"
  >包含識別敘述中的手稿所需要的資訊。</desc>
  <desc
    versionDate="2008-04-05"
    xml:lang="ja"
  >解説されている手書き資料を特定するために必要な情報を示す。</desc>
  <desc
    versionDate="2007-06-12"
    xml:lang="fr"
  >contient les informations requises pour identifier le manuscrit en cours de description.</desc>
  <desc
    versionDate="2007-05-04"
    xml:lang="es"
  >contiene la información necesaria para identificar el manuscrito que se examina.</desc>
  <desc
    versionDate="2007-01-21"
    xml:lang="it"
  >contiene l'informazione necessaria a identificare il manoscritto esaminato.</desc>
  <classes>
    <memberOf key="att.global" />
    <memberOf key="model.biblPart" />
  </classes>
  <content>
    <sequence>
      <sequence>
        <classRef key="model.placeNamePart" expand="sequenceOptional" />        
        <elementRef key="institution" minOccurs="0" />
        <elementRef key="repository" minOccurs="0" />
        <elementRef key="collection" minOccurs="0" maxOccurs="unbounded" />
        <elementRef key="idno" minOccurs="0" maxOccurs="unbounded" />
      </sequence>
      <alternate minOccurs="0" maxOccurs="unbounded">
        <elementRef key="msName" />
        <elementRef key="objectName" />
        <elementRef key="altIdentifier" />
      </alternate>
    </sequence>
  </content>
  <constraintSpec scheme="schematron" ident="msId_minimal" xml:lang="en">
    <constraint>
      <sch:rule context="tei:msIdentifier">
        <sch:report
          test="not( parent::tei:msPart )
                          and
                          ( child::*[1]/self::idno  or  child::*[1]/self::altIdentifier  or  normalize-space(.) eq '')"
        >An &lt;msIdentifier> must contain either a &lt;repository> or &lt;location>.</sch:report>
      </sch:rule>
    </constraint>
  </constraintSpec>
  <exemplum xml:lang="en">
    <egXML
      xmlns="http://www.tei-c.org/ns/Examples"
      xml:id="MSIDENTIFIER-egXML-ie"
    >
      <msIdentifier>
        <settlement>San Marino</settlement>
        <repository>Huntington Library</repository>
        <idno>MS.El.26.C.9</idno>
      </msIdentifier>
    </egXML>
  </exemplum>
  <exemplum versionDate="2008-04-06" xml:lang="fr">
    <egXML
      xmlns="http://www.tei-c.org/ns/Examples"
      xml:id="MSIDENTIFIER-egXML-og"
      source="#fr-ex-BnF-Reliures"
    >
      <msIdentifier>
        <country>France</country>
        <settlement>Paris</settlement>
        <repository
          xml:lang="fr"
        >Bibliothèque nationale de France. Réserve des livres rares&gt;</repository>
        <idno>B- 73</idno>
        <!-- dans le cas des recueils : cote uniquement sans les sous-cotes -->
        <altIdentifier>
          <idno>B-121</idno>
          <note
          > Cote de la bibliothèque royale au XVIIIe siècle (inscrite à l'encre, sur la
              doublure de tabis).</note>
        </altIdentifier>
        <altIdentifier>
          <idno>Double de B. 274. A (Réserve)</idno>
          <note
          >Cote inscrite face à la page de titre, en remplacement de la cote "1541",
            barrée</note>
        </altIdentifier>
      </msIdentifier>
    </egXML>
  </exemplum>
  <exemplum xml:lang="zh-TW">
    <egXML
      xmlns="http://www.tei-c.org/ns/Examples"
      xml:id="MSIDENTIFIER-egXML-oz"
    >
      <msIdentifier>
        <settlement>台北</settlement>
        <repository>故宮博物院</repository>
        <idno>MS.El.26.C.9</idno>
      </msIdentifier>
    </egXML>
  </exemplum>
  <listRef>
    <ptr target="#msid" />
  </listRef>
</elementSpec>

`````

## Option 2

`````json
{"printWidth":100,"xmlWhitespaceSensitivity":"ignore","xmlQuoteAttributes":"double","xmlSortAttributesByKey":true,"xmlSelfClosingSpace":false,"bracketSameLine":true,"singleAttributePerLine":true}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -110,10 +110,9 @@
     ident="msId_minimal"
     scheme="schematron">
     <constraint>
       <sch:rule context="tei:msIdentifier">
-        <sch:report
-          test="not( parent::tei:msPart )
+        <sch:report test="not( parent::tei:msPart )
                           and
                           ( child::*[1]/self::idno  or  child::*[1]/self::altIdentifier  or  normalize-space(.) eq '')">
           An &lt; msIdentifier> must contain either a &lt; repository> or &lt; location>.
         </sch:report>

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" encoding="UTF-8"?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<elementSpec
  xmlns="http://www.tei-c.org/ns/1.0"
  xmlns:sch="http://purl.oclc.org/dsdl/schematron"
  xml:id="MSIDENTIFIER"
  ident="msIdentifier"
  module="msdescription">
  <gloss
    xml:lang="en"
    versionDate="2007-07-04">
    manuscript identifier
  </gloss>
  <gloss
    xml:lang="ko"
    versionDate="2007-12-20">
    원고 확인소
  </gloss>
  <gloss
    xml:lang="zh-TW"
    versionDate="2007-05-02"/>
  <gloss
    xml:lang="es"
    versionDate="2008-04-06">
    identificador del manuscrito
  </gloss>
  <gloss
    xml:lang="fr"
    versionDate="2007-06-12">
    identifiant du manuscrit
  </gloss>
  <gloss
    xml:lang="it"
    versionDate="2007-11-06">
    identificatore del manoscritto
  </gloss>
  <desc
    xml:id="msidentifier.desc"
    xml:lang="en"
    versionDate="2019-01-17">
    contains the information required to identify the manuscript or similar object being described.
  </desc>
  <desc
    xml:lang="ko"
    versionDate="2007-12-20">
    기술되고 있는 원고를 식별하기 위해 필요한 정보를 포함한다.
  </desc>
  <desc
    xml:lang="zh-TW"
    versionDate="2007-05-02">
    包含識別敘述中的手稿所需要的資訊。
  </desc>
  <desc
    xml:lang="ja"
    versionDate="2008-04-05">
    解説されている手書き資料を特定するために必要な情報を示す。
  </desc>
  <desc
    xml:lang="fr"
    versionDate="2007-06-12">
    contient les informations requises pour identifier le manuscrit en cours de description.
  </desc>
  <desc
    xml:lang="es"
    versionDate="2007-05-04">
    contiene la información necesaria para identificar el manuscrito que se examina.
  </desc>
  <desc
    xml:lang="it"
    versionDate="2007-01-21">
    contiene l'informazione necessaria a identificare il manoscritto esaminato.
  </desc>
  <classes>
    <memberOf key="att.global"/>
    <memberOf key="model.biblPart"/>
  </classes>
  <content>
    <sequence>
      <sequence>
        <classRef
          expand="sequenceOptional"
          key="model.placeNamePart"/>
        <elementRef
          key="institution"
          minOccurs="0"/>
        <elementRef
          key="repository"
          minOccurs="0"/>
        <elementRef
          key="collection"
          maxOccurs="unbounded"
          minOccurs="0"/>
        <elementRef
          key="idno"
          maxOccurs="unbounded"
          minOccurs="0"/>
      </sequence>
      <alternate
        maxOccurs="unbounded"
        minOccurs="0">
        <elementRef key="msName"/>
        <elementRef key="objectName"/>
        <elementRef key="altIdentifier"/>
      </alternate>
    </sequence>
  </content>
  <constraintSpec
    xml:lang="en"
    ident="msId_minimal"
    scheme="schematron">
    <constraint>
      <sch:rule context="tei:msIdentifier">
        <sch:report test="not( parent::tei:msPart )
                          and
                          ( child::*[1]/self::idno  or  child::*[1]/self::altIdentifier  or  normalize-space(.) eq '')">
          An &lt; msIdentifier> must contain either a &lt; repository> or &lt; location>.
        </sch:report>
      </sch:rule>
    </constraint>
  </constraintSpec>
  <exemplum xml:lang="en">
    <egXML
      xmlns="http://www.tei-c.org/ns/Examples"
      xml:id="MSIDENTIFIER-egXML-ie">
      <msIdentifier>
        <settlement>San Marino</settlement>
        <repository>Huntington Library</repository>
        <idno>MS.El.26.C.9</idno>
      </msIdentifier>
    </egXML>
  </exemplum>
  <exemplum
    xml:lang="fr"
    versionDate="2008-04-06">
    <egXML
      xmlns="http://www.tei-c.org/ns/Examples"
      xml:id="MSIDENTIFIER-egXML-og"
      source="#fr-ex-BnF-Reliures">
      <msIdentifier>
        <country>France</country>
        <settlement>Paris</settlement>
        <repository xml:lang="fr">
          Bibliothèque nationale de France. Réserve des livres rares &gt;
        </repository>
        <idno>B- 73</idno>
        <!-- dans le cas des recueils : cote uniquement sans les sous-cotes -->
        <altIdentifier>
          <idno>B-121</idno>
          <note>
            Cote de la bibliothèque royale au XVIIIe siècle (inscrite à l'encre, sur la
              doublure de tabis).
          </note>
        </altIdentifier>
        <altIdentifier>
          <idno>Double de B. 274. A (Réserve)</idno>
          <note>
            Cote inscrite face à la page de titre, en remplacement de la cote "1541",
            barrée
          </note>
        </altIdentifier>
      </msIdentifier>
    </egXML>
  </exemplum>
  <exemplum xml:lang="zh-TW">
    <egXML
      xmlns="http://www.tei-c.org/ns/Examples"
      xml:id="MSIDENTIFIER-egXML-oz">
      <msIdentifier>
        <settlement>台北</settlement>
        <repository>故宮博物院</repository>
        <idno>MS.El.26.C.9</idno>
      </msIdentifier>
    </egXML>
  </exemplum>
  <listRef>
    <ptr target="#msid"/>
  </listRef>
</elementSpec>

`````

### Expected (prettier)

`````xml
<?xml version="1.0" encoding="UTF-8"?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<elementSpec
  xmlns="http://www.tei-c.org/ns/1.0"
  xmlns:sch="http://purl.oclc.org/dsdl/schematron"
  xml:id="MSIDENTIFIER"
  ident="msIdentifier"
  module="msdescription">
  <gloss
    xml:lang="en"
    versionDate="2007-07-04">
    manuscript identifier
  </gloss>
  <gloss
    xml:lang="ko"
    versionDate="2007-12-20">
    원고 확인소
  </gloss>
  <gloss
    xml:lang="zh-TW"
    versionDate="2007-05-02"/>
  <gloss
    xml:lang="es"
    versionDate="2008-04-06">
    identificador del manuscrito
  </gloss>
  <gloss
    xml:lang="fr"
    versionDate="2007-06-12">
    identifiant du manuscrit
  </gloss>
  <gloss
    xml:lang="it"
    versionDate="2007-11-06">
    identificatore del manoscritto
  </gloss>
  <desc
    xml:id="msidentifier.desc"
    xml:lang="en"
    versionDate="2019-01-17">
    contains the information required to identify the manuscript or similar object being described.
  </desc>
  <desc
    xml:lang="ko"
    versionDate="2007-12-20">
    기술되고 있는 원고를 식별하기 위해 필요한 정보를 포함한다.
  </desc>
  <desc
    xml:lang="zh-TW"
    versionDate="2007-05-02">
    包含識別敘述中的手稿所需要的資訊。
  </desc>
  <desc
    xml:lang="ja"
    versionDate="2008-04-05">
    解説されている手書き資料を特定するために必要な情報を示す。
  </desc>
  <desc
    xml:lang="fr"
    versionDate="2007-06-12">
    contient les informations requises pour identifier le manuscrit en cours de description.
  </desc>
  <desc
    xml:lang="es"
    versionDate="2007-05-04">
    contiene la información necesaria para identificar el manuscrito que se examina.
  </desc>
  <desc
    xml:lang="it"
    versionDate="2007-01-21">
    contiene l'informazione necessaria a identificare il manoscritto esaminato.
  </desc>
  <classes>
    <memberOf key="att.global"/>
    <memberOf key="model.biblPart"/>
  </classes>
  <content>
    <sequence>
      <sequence>
        <classRef
          expand="sequenceOptional"
          key="model.placeNamePart"/>
        <elementRef
          key="institution"
          minOccurs="0"/>
        <elementRef
          key="repository"
          minOccurs="0"/>
        <elementRef
          key="collection"
          maxOccurs="unbounded"
          minOccurs="0"/>
        <elementRef
          key="idno"
          maxOccurs="unbounded"
          minOccurs="0"/>
      </sequence>
      <alternate
        maxOccurs="unbounded"
        minOccurs="0">
        <elementRef key="msName"/>
        <elementRef key="objectName"/>
        <elementRef key="altIdentifier"/>
      </alternate>
    </sequence>
  </content>
  <constraintSpec
    xml:lang="en"
    ident="msId_minimal"
    scheme="schematron">
    <constraint>
      <sch:rule context="tei:msIdentifier">
        <sch:report
          test="not( parent::tei:msPart )
                          and
                          ( child::*[1]/self::idno  or  child::*[1]/self::altIdentifier  or  normalize-space(.) eq '')">
          An &lt; msIdentifier> must contain either a &lt; repository> or &lt; location>.
        </sch:report>
      </sch:rule>
    </constraint>
  </constraintSpec>
  <exemplum xml:lang="en">
    <egXML
      xmlns="http://www.tei-c.org/ns/Examples"
      xml:id="MSIDENTIFIER-egXML-ie">
      <msIdentifier>
        <settlement>San Marino</settlement>
        <repository>Huntington Library</repository>
        <idno>MS.El.26.C.9</idno>
      </msIdentifier>
    </egXML>
  </exemplum>
  <exemplum
    xml:lang="fr"
    versionDate="2008-04-06">
    <egXML
      xmlns="http://www.tei-c.org/ns/Examples"
      xml:id="MSIDENTIFIER-egXML-og"
      source="#fr-ex-BnF-Reliures">
      <msIdentifier>
        <country>France</country>
        <settlement>Paris</settlement>
        <repository xml:lang="fr">
          Bibliothèque nationale de France. Réserve des livres rares &gt;
        </repository>
        <idno>B- 73</idno>
        <!-- dans le cas des recueils : cote uniquement sans les sous-cotes -->
        <altIdentifier>
          <idno>B-121</idno>
          <note>
            Cote de la bibliothèque royale au XVIIIe siècle (inscrite à l'encre, sur la
              doublure de tabis).
          </note>
        </altIdentifier>
        <altIdentifier>
          <idno>Double de B. 274. A (Réserve)</idno>
          <note>
            Cote inscrite face à la page de titre, en remplacement de la cote "1541",
            barrée
          </note>
        </altIdentifier>
      </msIdentifier>
    </egXML>
  </exemplum>
  <exemplum xml:lang="zh-TW">
    <egXML
      xmlns="http://www.tei-c.org/ns/Examples"
      xml:id="MSIDENTIFIER-egXML-oz">
      <msIdentifier>
        <settlement>台北</settlement>
        <repository>故宮博物院</repository>
        <idno>MS.El.26.C.9</idno>
      </msIdentifier>
    </egXML>
  </exemplum>
  <listRef>
    <ptr target="#msid"/>
  </listRef>
</elementSpec>

`````

## Option 3

`````json
{"printWidth":120,"xmlWhitespaceSensitivity":"preserve","xmlQuoteAttributes":"single"}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -56,13 +56,11 @@
   </content>
   <constraintSpec scheme='schematron' ident='msId_minimal' xml:lang='en'>
     <constraint>
       <sch:rule context='tei:msIdentifier'>
-        <sch:report
-          test='not( parent::tei:msPart )
+        <sch:report test='not( parent::tei:msPart )
                           and
-                          ( child::*[1]/self::idno  or  child::*[1]/self::altIdentifier  or  normalize-space(.) eq &apos;&apos;)'
-        >An &lt;msIdentifier> must contain either a &lt;repository> or &lt;location>.</sch:report>
+                          ( child::*[1]/self::idno  or  child::*[1]/self::altIdentifier  or  normalize-space(.) eq &apos;&apos;)'>An &lt;msIdentifier> must contain either a &lt;repository> or &lt;location>.</sch:report>
       </sch:rule>
     </constraint>
   </constraintSpec>
   <exemplum xml:lang='en'>

`````

### Actual (oxfmt)

`````xml
<?xml version='1.0' encoding='UTF-8' ?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<elementSpec
  xmlns='http://www.tei-c.org/ns/1.0'
  xmlns:sch='http://purl.oclc.org/dsdl/schematron'
  module='msdescription'
  xml:id='MSIDENTIFIER'
  ident='msIdentifier'
>
  <gloss versionDate='2007-07-04' xml:lang='en'>manuscript identifier</gloss>
  <gloss versionDate='2007-12-20' xml:lang='ko'>원고 확인소</gloss>
  <gloss versionDate='2007-05-02' xml:lang='zh-TW' />
  <gloss versionDate='2008-04-06' xml:lang='es'>identificador del manuscrito</gloss>
  <gloss versionDate='2007-06-12' xml:lang='fr'>identifiant du manuscrit</gloss>
  <gloss versionDate='2007-11-06' xml:lang='it'>identificatore del manoscritto</gloss>
  <desc
    versionDate='2019-01-17'
    xml:lang='en'
    xml:id='msidentifier.desc'
  >contains the information required to identify the manuscript or similar object being described.</desc>
  <desc versionDate='2007-12-20' xml:lang='ko'>기술되고 있는 원고를 식별하기 위해 필요한 정보를 포함한다.</desc>
  <desc versionDate='2007-05-02' xml:lang='zh-TW'>包含識別敘述中的手稿所需要的資訊。</desc>
  <desc versionDate='2008-04-05' xml:lang='ja'>解説されている手書き資料を特定するために必要な情報を示す。</desc>
  <desc
    versionDate='2007-06-12'
    xml:lang='fr'
  >contient les informations requises pour identifier le manuscrit en cours de description.</desc>
  <desc
    versionDate='2007-05-04'
    xml:lang='es'
  >contiene la información necesaria para identificar el manuscrito que se examina.</desc>
  <desc
    versionDate='2007-01-21'
    xml:lang='it'
  >contiene l'informazione necessaria a identificare il manoscritto esaminato.</desc>
  <classes>
    <memberOf key='att.global' />
    <memberOf key='model.biblPart' />
  </classes>
  <content>
    <sequence>
      <sequence>
        <classRef key='model.placeNamePart' expand='sequenceOptional' />
        <elementRef key='institution' minOccurs='0' />
        <elementRef key='repository' minOccurs='0' />
        <elementRef key='collection' minOccurs='0' maxOccurs='unbounded' />
        <elementRef key='idno' minOccurs='0' maxOccurs='unbounded' />
      </sequence>
      <alternate minOccurs='0' maxOccurs='unbounded'>
        <elementRef key='msName' />
        <elementRef key='objectName' />
        <elementRef key='altIdentifier' />
      </alternate>
    </sequence>
  </content>
  <constraintSpec scheme='schematron' ident='msId_minimal' xml:lang='en'>
    <constraint>
      <sch:rule context='tei:msIdentifier'>
        <sch:report test='not( parent::tei:msPart )
                          and
                          ( child::*[1]/self::idno  or  child::*[1]/self::altIdentifier  or  normalize-space(.) eq &apos;&apos;)'>An &lt;msIdentifier> must contain either a &lt;repository> or &lt;location>.</sch:report>
      </sch:rule>
    </constraint>
  </constraintSpec>
  <exemplum xml:lang='en'>
    <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='MSIDENTIFIER-egXML-ie'>
      <msIdentifier>
        <settlement>San Marino</settlement>
        <repository>Huntington Library</repository>
        <idno>MS.El.26.C.9</idno>
      </msIdentifier>
    </egXML>
  </exemplum>
  <exemplum versionDate='2008-04-06' xml:lang='fr'>
    <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='MSIDENTIFIER-egXML-og' source='#fr-ex-BnF-Reliures'>
      <msIdentifier>
        <country>France</country>
        <settlement>Paris</settlement>
        <repository xml:lang='fr'>Bibliothèque nationale de France. Réserve des livres rares&gt;</repository>
        <idno>B- 73</idno>
        <!-- dans le cas des recueils : cote uniquement sans les sous-cotes -->
        <altIdentifier>
          <idno>B-121</idno>
          <note> Cote de la bibliothèque royale au XVIIIe siècle (inscrite à l'encre, sur la
              doublure de tabis).</note>
        </altIdentifier>
        <altIdentifier>
          <idno>Double de B. 274. A (Réserve)</idno>
          <note>Cote inscrite face à la page de titre, en remplacement de la cote "1541",
            barrée</note>
        </altIdentifier>
      </msIdentifier>
    </egXML>
  </exemplum>
  <exemplum xml:lang='zh-TW'>
    <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='MSIDENTIFIER-egXML-oz'>
      <msIdentifier>
        <settlement>台北</settlement>
        <repository>故宮博物院</repository>
        <idno>MS.El.26.C.9</idno>
      </msIdentifier>
    </egXML>
  </exemplum>
  <listRef>
    <ptr target='#msid' />
  </listRef>
</elementSpec>

`````

### Expected (prettier)

`````xml
<?xml version='1.0' encoding='UTF-8' ?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<elementSpec
  xmlns='http://www.tei-c.org/ns/1.0'
  xmlns:sch='http://purl.oclc.org/dsdl/schematron'
  module='msdescription'
  xml:id='MSIDENTIFIER'
  ident='msIdentifier'
>
  <gloss versionDate='2007-07-04' xml:lang='en'>manuscript identifier</gloss>
  <gloss versionDate='2007-12-20' xml:lang='ko'>원고 확인소</gloss>
  <gloss versionDate='2007-05-02' xml:lang='zh-TW' />
  <gloss versionDate='2008-04-06' xml:lang='es'>identificador del manuscrito</gloss>
  <gloss versionDate='2007-06-12' xml:lang='fr'>identifiant du manuscrit</gloss>
  <gloss versionDate='2007-11-06' xml:lang='it'>identificatore del manoscritto</gloss>
  <desc
    versionDate='2019-01-17'
    xml:lang='en'
    xml:id='msidentifier.desc'
  >contains the information required to identify the manuscript or similar object being described.</desc>
  <desc versionDate='2007-12-20' xml:lang='ko'>기술되고 있는 원고를 식별하기 위해 필요한 정보를 포함한다.</desc>
  <desc versionDate='2007-05-02' xml:lang='zh-TW'>包含識別敘述中的手稿所需要的資訊。</desc>
  <desc versionDate='2008-04-05' xml:lang='ja'>解説されている手書き資料を特定するために必要な情報を示す。</desc>
  <desc
    versionDate='2007-06-12'
    xml:lang='fr'
  >contient les informations requises pour identifier le manuscrit en cours de description.</desc>
  <desc
    versionDate='2007-05-04'
    xml:lang='es'
  >contiene la información necesaria para identificar el manuscrito que se examina.</desc>
  <desc
    versionDate='2007-01-21'
    xml:lang='it'
  >contiene l'informazione necessaria a identificare il manoscritto esaminato.</desc>
  <classes>
    <memberOf key='att.global' />
    <memberOf key='model.biblPart' />
  </classes>
  <content>
    <sequence>
      <sequence>
        <classRef key='model.placeNamePart' expand='sequenceOptional' />
        <elementRef key='institution' minOccurs='0' />
        <elementRef key='repository' minOccurs='0' />
        <elementRef key='collection' minOccurs='0' maxOccurs='unbounded' />
        <elementRef key='idno' minOccurs='0' maxOccurs='unbounded' />
      </sequence>
      <alternate minOccurs='0' maxOccurs='unbounded'>
        <elementRef key='msName' />
        <elementRef key='objectName' />
        <elementRef key='altIdentifier' />
      </alternate>
    </sequence>
  </content>
  <constraintSpec scheme='schematron' ident='msId_minimal' xml:lang='en'>
    <constraint>
      <sch:rule context='tei:msIdentifier'>
        <sch:report
          test='not( parent::tei:msPart )
                          and
                          ( child::*[1]/self::idno  or  child::*[1]/self::altIdentifier  or  normalize-space(.) eq &apos;&apos;)'
        >An &lt;msIdentifier> must contain either a &lt;repository> or &lt;location>.</sch:report>
      </sch:rule>
    </constraint>
  </constraintSpec>
  <exemplum xml:lang='en'>
    <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='MSIDENTIFIER-egXML-ie'>
      <msIdentifier>
        <settlement>San Marino</settlement>
        <repository>Huntington Library</repository>
        <idno>MS.El.26.C.9</idno>
      </msIdentifier>
    </egXML>
  </exemplum>
  <exemplum versionDate='2008-04-06' xml:lang='fr'>
    <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='MSIDENTIFIER-egXML-og' source='#fr-ex-BnF-Reliures'>
      <msIdentifier>
        <country>France</country>
        <settlement>Paris</settlement>
        <repository xml:lang='fr'>Bibliothèque nationale de France. Réserve des livres rares&gt;</repository>
        <idno>B- 73</idno>
        <!-- dans le cas des recueils : cote uniquement sans les sous-cotes -->
        <altIdentifier>
          <idno>B-121</idno>
          <note> Cote de la bibliothèque royale au XVIIIe siècle (inscrite à l'encre, sur la
              doublure de tabis).</note>
        </altIdentifier>
        <altIdentifier>
          <idno>Double de B. 274. A (Réserve)</idno>
          <note>Cote inscrite face à la page de titre, en remplacement de la cote "1541",
            barrée</note>
        </altIdentifier>
      </msIdentifier>
    </egXML>
  </exemplum>
  <exemplum xml:lang='zh-TW'>
    <egXML xmlns='http://www.tei-c.org/ns/Examples' xml:id='MSIDENTIFIER-egXML-oz'>
      <msIdentifier>
        <settlement>台北</settlement>
        <repository>故宮博物院</repository>
        <idno>MS.El.26.C.9</idno>
      </msIdentifier>
    </egXML>
  </exemplum>
  <listRef>
    <ptr target='#msid' />
  </listRef>
</elementSpec>

`````
