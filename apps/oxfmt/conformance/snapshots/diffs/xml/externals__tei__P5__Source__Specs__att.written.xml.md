# externals/tei/P5/Source/Specs/att.written.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,59 @@
-ERROR
\ No newline at end of file
+<?xml version="1.0" encoding="UTF-8" ?>
+<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
+<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" 
+ type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
+<classSpec
+  xmlns="http://www.tei-c.org/ns/1.0"
+  module="tei"
+  type="atts"
+  ident="att.written"
+>
+  <desc
+    versionDate="2021-08-22"
+    xml:lang="en"
+  >provides attributes to indicate the hand in which
+    the content of an element was written in the source being transcribed.</desc>
+  <desc
+    versionDate="2024-08-16"
+    xml:lang="de"
+  >stellt Attribute bereit, um anzuzeigen, von welcher
+    Hand der Inhalt eines Elements in der transkribierten Quelle stammt.</desc>
+  <classes />
+  <attList>
+    <attDef ident="hand" usage="opt">
+      <desc versionDate="2018-06-15" xml:lang="en">points to a <gi
+        >handNote</gi> element describing the hand considered responsible for the
+        content of the element concerned.</desc>
+      <desc
+        versionDate="2007-12-20"
+        xml:lang="ko"
+      >간섭을 만든 당사자의 필적을 나타낸다.</desc>
+      <desc
+        versionDate="2008-04-05"
+        xml:lang="ja"
+      >当該調整を行った主体の筆致を特定する。</desc>
+      <desc
+        versionDate="2008-03-30"
+        xml:lang="fr"
+      >signale la main de celui qui est intervenue.</desc>
+      <desc
+        versionDate="2007-01-21"
+        xml:lang="it"
+      >indica il responsabile dell'aggiunta o della cancellazione.</desc>
+      <desc
+        versionDate="2007-05-04"
+        xml:lang="es"
+      >indica el responsable de la adición o de la omisión.</desc>
+      <datatype>
+        <dataRef key="teidata.pointer" />
+      </datatype>
+      <!--      <valDesc>must refer to a <gi>handNote</gi> element, typically
+        declared in the document header (see section <ptr target="#PHDH"/>).</valDesc>
+        <valDesc versionDate="2009-05-28" xml:lang="fr">doit faire référence à un élément <gi>handNote</gi>, en général déclaré dans l'en-tête TEI (voir la section <ptr target="#PHDH"/>).</valDesc>-->
+      <!-- shdnt there be a constraintspec for this? LB 2013-12-09 -->
+    </attDef>
+  </attList>
+  <listRef>
+    <ptr target="#STECAT" />
+  </listRef>
+</classSpec>

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" encoding="UTF-8" ?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" 
 type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<classSpec
  xmlns="http://www.tei-c.org/ns/1.0"
  module="tei"
  type="atts"
  ident="att.written"
>
  <desc
    versionDate="2021-08-22"
    xml:lang="en"
  >provides attributes to indicate the hand in which
    the content of an element was written in the source being transcribed.</desc>
  <desc
    versionDate="2024-08-16"
    xml:lang="de"
  >stellt Attribute bereit, um anzuzeigen, von welcher
    Hand der Inhalt eines Elements in der transkribierten Quelle stammt.</desc>
  <classes />
  <attList>
    <attDef ident="hand" usage="opt">
      <desc versionDate="2018-06-15" xml:lang="en">points to a <gi
        >handNote</gi> element describing the hand considered responsible for the
        content of the element concerned.</desc>
      <desc
        versionDate="2007-12-20"
        xml:lang="ko"
      >간섭을 만든 당사자의 필적을 나타낸다.</desc>
      <desc
        versionDate="2008-04-05"
        xml:lang="ja"
      >当該調整を行った主体の筆致を特定する。</desc>
      <desc
        versionDate="2008-03-30"
        xml:lang="fr"
      >signale la main de celui qui est intervenue.</desc>
      <desc
        versionDate="2007-01-21"
        xml:lang="it"
      >indica il responsabile dell'aggiunta o della cancellazione.</desc>
      <desc
        versionDate="2007-05-04"
        xml:lang="es"
      >indica el responsable de la adición o de la omisión.</desc>
      <datatype>
        <dataRef key="teidata.pointer" />
      </datatype>
      <!--      <valDesc>must refer to a <gi>handNote</gi> element, typically
        declared in the document header (see section <ptr target="#PHDH"/>).</valDesc>
        <valDesc versionDate="2009-05-28" xml:lang="fr">doit faire référence à un élément <gi>handNote</gi>, en général déclaré dans l'en-tête TEI (voir la section <ptr target="#PHDH"/>).</valDesc>-->
      <!-- shdnt there be a constraintspec for this? LB 2013-12-09 -->
    </attDef>
  </attList>
  <listRef>
    <ptr target="#STECAT" />
  </listRef>
</classSpec>

`````

### Expected (prettier)

`````xml
ERROR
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
@@ -1,1 +1,72 @@
-ERROR
\ No newline at end of file
+<?xml version="1.0" encoding="UTF-8"?>
+<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
+<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" 
+ type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
+<classSpec
+  xmlns="http://www.tei-c.org/ns/1.0"
+  ident="att.written"
+  module="tei"
+  type="atts">
+  <desc
+    xml:lang="en"
+    versionDate="2021-08-22">
+    provides attributes to indicate the hand in which
+    the content of an element was written in the source being transcribed.
+  </desc>
+  <desc
+    xml:lang="de"
+    versionDate="2024-08-16">
+    stellt Attribute bereit, um anzuzeigen, von welcher
+    Hand der Inhalt eines Elements in der transkribierten Quelle stammt.
+  </desc>
+  <classes/>
+  <attList>
+    <attDef
+      ident="hand"
+      usage="opt">
+      <desc
+        xml:lang="en"
+        versionDate="2018-06-15">
+        points to a
+        <gi>handNote</gi>
+        element describing the hand considered responsible for the
+        content of the element concerned.
+      </desc>
+      <desc
+        xml:lang="ko"
+        versionDate="2007-12-20">
+        간섭을 만든 당사자의 필적을 나타낸다.
+      </desc>
+      <desc
+        xml:lang="ja"
+        versionDate="2008-04-05">
+        当該調整を行った主体の筆致を特定する。
+      </desc>
+      <desc
+        xml:lang="fr"
+        versionDate="2008-03-30">
+        signale la main de celui qui est intervenue.
+      </desc>
+      <desc
+        xml:lang="it"
+        versionDate="2007-01-21">
+        indica il responsabile dell'aggiunta o della cancellazione.
+      </desc>
+      <desc
+        xml:lang="es"
+        versionDate="2007-05-04">
+        indica el responsable de la adición o de la omisión.
+      </desc>
+      <datatype>
+        <dataRef key="teidata.pointer"/>
+      </datatype>
+      <!--      <valDesc>must refer to a <gi>handNote</gi> element, typically
+        declared in the document header (see section <ptr target="#PHDH"/>).</valDesc>
+        <valDesc versionDate="2009-05-28" xml:lang="fr">doit faire référence à un élément <gi>handNote</gi>, en général déclaré dans l'en-tête TEI (voir la section <ptr target="#PHDH"/>).</valDesc>-->
+      <!-- shdnt there be a constraintspec for this? LB 2013-12-09 -->
+    </attDef>
+  </attList>
+  <listRef>
+    <ptr target="#STECAT"/>
+  </listRef>
+</classSpec>

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" encoding="UTF-8"?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" 
 type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<classSpec
  xmlns="http://www.tei-c.org/ns/1.0"
  ident="att.written"
  module="tei"
  type="atts">
  <desc
    xml:lang="en"
    versionDate="2021-08-22">
    provides attributes to indicate the hand in which
    the content of an element was written in the source being transcribed.
  </desc>
  <desc
    xml:lang="de"
    versionDate="2024-08-16">
    stellt Attribute bereit, um anzuzeigen, von welcher
    Hand der Inhalt eines Elements in der transkribierten Quelle stammt.
  </desc>
  <classes/>
  <attList>
    <attDef
      ident="hand"
      usage="opt">
      <desc
        xml:lang="en"
        versionDate="2018-06-15">
        points to a
        <gi>handNote</gi>
        element describing the hand considered responsible for the
        content of the element concerned.
      </desc>
      <desc
        xml:lang="ko"
        versionDate="2007-12-20">
        간섭을 만든 당사자의 필적을 나타낸다.
      </desc>
      <desc
        xml:lang="ja"
        versionDate="2008-04-05">
        当該調整を行った主体の筆致を特定する。
      </desc>
      <desc
        xml:lang="fr"
        versionDate="2008-03-30">
        signale la main de celui qui est intervenue.
      </desc>
      <desc
        xml:lang="it"
        versionDate="2007-01-21">
        indica il responsabile dell'aggiunta o della cancellazione.
      </desc>
      <desc
        xml:lang="es"
        versionDate="2007-05-04">
        indica el responsable de la adición o de la omisión.
      </desc>
      <datatype>
        <dataRef key="teidata.pointer"/>
      </datatype>
      <!--      <valDesc>must refer to a <gi>handNote</gi> element, typically
        declared in the document header (see section <ptr target="#PHDH"/>).</valDesc>
        <valDesc versionDate="2009-05-28" xml:lang="fr">doit faire référence à un élément <gi>handNote</gi>, en général déclaré dans l'en-tête TEI (voir la section <ptr target="#PHDH"/>).</valDesc>-->
      <!-- shdnt there be a constraintspec for this? LB 2013-12-09 -->
    </attDef>
  </attList>
  <listRef>
    <ptr target="#STECAT"/>
  </listRef>
</classSpec>

`````

### Expected (prettier)

`````xml
ERROR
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
@@ -1,1 +1,33 @@
-ERROR
\ No newline at end of file
+<?xml version='1.0' encoding='UTF-8' ?>
+<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
+<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" 
+ type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
+<classSpec xmlns='http://www.tei-c.org/ns/1.0' module='tei' type='atts' ident='att.written'>
+  <desc versionDate='2021-08-22' xml:lang='en'>provides attributes to indicate the hand in which
+    the content of an element was written in the source being transcribed.</desc>
+  <desc versionDate='2024-08-16' xml:lang='de'>stellt Attribute bereit, um anzuzeigen, von welcher
+    Hand der Inhalt eines Elements in der transkribierten Quelle stammt.</desc>
+  <classes />
+  <attList>
+    <attDef ident='hand' usage='opt'>
+      <desc versionDate='2018-06-15' xml:lang='en'>points to a <gi
+      >handNote</gi> element describing the hand considered responsible for the
+        content of the element concerned.</desc>
+      <desc versionDate='2007-12-20' xml:lang='ko'>간섭을 만든 당사자의 필적을 나타낸다.</desc>
+      <desc versionDate='2008-04-05' xml:lang='ja'>当該調整を行った主体の筆致を特定する。</desc>
+      <desc versionDate='2008-03-30' xml:lang='fr'>signale la main de celui qui est intervenue.</desc>
+      <desc versionDate='2007-01-21' xml:lang='it'>indica il responsabile dell'aggiunta o della cancellazione.</desc>
+      <desc versionDate='2007-05-04' xml:lang='es'>indica el responsable de la adición o de la omisión.</desc>
+      <datatype>
+        <dataRef key='teidata.pointer' />
+      </datatype>
+      <!--      <valDesc>must refer to a <gi>handNote</gi> element, typically
+        declared in the document header (see section <ptr target="#PHDH"/>).</valDesc>
+        <valDesc versionDate="2009-05-28" xml:lang="fr">doit faire référence à un élément <gi>handNote</gi>, en général déclaré dans l'en-tête TEI (voir la section <ptr target="#PHDH"/>).</valDesc>-->
+      <!-- shdnt there be a constraintspec for this? LB 2013-12-09 -->
+    </attDef>
+  </attList>
+  <listRef>
+    <ptr target='#STECAT' />
+  </listRef>
+</classSpec>

`````

### Actual (oxfmt)

`````xml
<?xml version='1.0' encoding='UTF-8' ?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" 
 type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<classSpec xmlns='http://www.tei-c.org/ns/1.0' module='tei' type='atts' ident='att.written'>
  <desc versionDate='2021-08-22' xml:lang='en'>provides attributes to indicate the hand in which
    the content of an element was written in the source being transcribed.</desc>
  <desc versionDate='2024-08-16' xml:lang='de'>stellt Attribute bereit, um anzuzeigen, von welcher
    Hand der Inhalt eines Elements in der transkribierten Quelle stammt.</desc>
  <classes />
  <attList>
    <attDef ident='hand' usage='opt'>
      <desc versionDate='2018-06-15' xml:lang='en'>points to a <gi
      >handNote</gi> element describing the hand considered responsible for the
        content of the element concerned.</desc>
      <desc versionDate='2007-12-20' xml:lang='ko'>간섭을 만든 당사자의 필적을 나타낸다.</desc>
      <desc versionDate='2008-04-05' xml:lang='ja'>当該調整を行った主体の筆致を特定する。</desc>
      <desc versionDate='2008-03-30' xml:lang='fr'>signale la main de celui qui est intervenue.</desc>
      <desc versionDate='2007-01-21' xml:lang='it'>indica il responsabile dell'aggiunta o della cancellazione.</desc>
      <desc versionDate='2007-05-04' xml:lang='es'>indica el responsable de la adición o de la omisión.</desc>
      <datatype>
        <dataRef key='teidata.pointer' />
      </datatype>
      <!--      <valDesc>must refer to a <gi>handNote</gi> element, typically
        declared in the document header (see section <ptr target="#PHDH"/>).</valDesc>
        <valDesc versionDate="2009-05-28" xml:lang="fr">doit faire référence à un élément <gi>handNote</gi>, en général déclaré dans l'en-tête TEI (voir la section <ptr target="#PHDH"/>).</valDesc>-->
      <!-- shdnt there be a constraintspec for this? LB 2013-12-09 -->
    </attDef>
  </attList>
  <listRef>
    <ptr target='#STECAT' />
  </listRef>
</classSpec>

`````

### Expected (prettier)

`````xml
ERROR
`````
