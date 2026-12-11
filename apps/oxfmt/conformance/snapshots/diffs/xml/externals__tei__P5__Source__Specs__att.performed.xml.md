# externals/tei/P5/Source/Specs/att.performed.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,63 @@
-ERROR
\ No newline at end of file
+<?xml version="1.0" encoding="UTF-8" ?>
+<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
+<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" 
+  type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
+<classSpec
+  xmlns="http://www.tei-c.org/ns/1.0"
+  module="drama"
+  type="atts"
+  ident="att.performed"
+>
+  <desc
+    versionDate="2026-03-03"
+    xml:lang="en"
+  >provides attributes to specify performance-based information.</desc>
+  <attList>
+    <attDef ident="perf" usage="opt">
+      <gloss versionDate="2007-07-04" xml:lang="en">performance</gloss>
+      <gloss versionDate="2007-12-20" xml:lang="ko">연기</gloss>
+      <gloss versionDate="2008-04-06" xml:lang="es">función</gloss>
+      <gloss versionDate="2008-03-30" xml:lang="fr">jeu</gloss>
+      <gloss versionDate="2007-11-06" xml:lang="it">rappresentazione</gloss>
+      <desc
+        versionDate="2026-03-03"
+        xml:lang="en"
+      >identifies the performance or performances in which this element occurred.</desc>
+      <!--JT (2026-03-03): These descs are from the performance attribute formerly
+        defined on move. They are likely close to correct, but will need to be fixed slightly-->
+      <desc
+        versionDate="2007-12-20"
+        xml:lang="ko"
+      >명시된 대로 이동할 때의 연기를 명시한다.</desc>
+      <desc
+        versionDate="2007-05-02"
+        xml:lang="zh-TW"
+      >指明這項舞台動作出現在哪些演出中。</desc>
+      <desc
+        versionDate="2008-04-06"
+        xml:lang="es"
+      >identifica la puesta en escena en la cual este movimiento se produjo según lo especificado.</desc>
+      <desc versionDate="2008-04-05" xml:lang="ja">当該動きの演技を示す。</desc>
+      <desc
+        versionDate="2007-06-12"
+        xml:lang="fr"
+      >identifie la ou les représentations au cours desquelles s'est effectué le déplacement décrit.</desc>
+      <desc
+        versionDate="2007-01-21"
+        xml:lang="it"
+      >indica la rappresentazione o le rappresentazioni in cui il movimento è stato eseguito così come specificato.</desc>
+      <datatype maxOccurs="unbounded"><dataRef
+          key="teidata.pointer"
+        /></datatype>
+      <remarks
+        versionDate="2026-07-05"
+        ident="att.performed-attr.perf-remarks"
+        xml:lang="en"
+      >
+        <p>The <att
+          >perf</att> attribute contains one or more pointers to a canonical description of the performance, typically described by a <gi
+          >performance</gi> or <gi>event</gi> element.</p>
+      </remarks>
+    </attDef>
+  </attList>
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
  module="drama"
  type="atts"
  ident="att.performed"
>
  <desc
    versionDate="2026-03-03"
    xml:lang="en"
  >provides attributes to specify performance-based information.</desc>
  <attList>
    <attDef ident="perf" usage="opt">
      <gloss versionDate="2007-07-04" xml:lang="en">performance</gloss>
      <gloss versionDate="2007-12-20" xml:lang="ko">연기</gloss>
      <gloss versionDate="2008-04-06" xml:lang="es">función</gloss>
      <gloss versionDate="2008-03-30" xml:lang="fr">jeu</gloss>
      <gloss versionDate="2007-11-06" xml:lang="it">rappresentazione</gloss>
      <desc
        versionDate="2026-03-03"
        xml:lang="en"
      >identifies the performance or performances in which this element occurred.</desc>
      <!--JT (2026-03-03): These descs are from the performance attribute formerly
        defined on move. They are likely close to correct, but will need to be fixed slightly-->
      <desc
        versionDate="2007-12-20"
        xml:lang="ko"
      >명시된 대로 이동할 때의 연기를 명시한다.</desc>
      <desc
        versionDate="2007-05-02"
        xml:lang="zh-TW"
      >指明這項舞台動作出現在哪些演出中。</desc>
      <desc
        versionDate="2008-04-06"
        xml:lang="es"
      >identifica la puesta en escena en la cual este movimiento se produjo según lo especificado.</desc>
      <desc versionDate="2008-04-05" xml:lang="ja">当該動きの演技を示す。</desc>
      <desc
        versionDate="2007-06-12"
        xml:lang="fr"
      >identifie la ou les représentations au cours desquelles s'est effectué le déplacement décrit.</desc>
      <desc
        versionDate="2007-01-21"
        xml:lang="it"
      >indica la rappresentazione o le rappresentazioni in cui il movimento è stato eseguito così come specificato.</desc>
      <datatype maxOccurs="unbounded"><dataRef
          key="teidata.pointer"
        /></datatype>
      <remarks
        versionDate="2026-07-05"
        ident="att.performed-attr.perf-remarks"
        xml:lang="en"
      >
        <p>The <att
          >perf</att> attribute contains one or more pointers to a canonical description of the performance, typically described by a <gi
          >performance</gi> or <gi>event</gi> element.</p>
      </remarks>
    </attDef>
  </attList>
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
@@ -1,1 +1,103 @@
-ERROR
\ No newline at end of file
+<?xml version="1.0" encoding="UTF-8"?>
+<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
+<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" 
+  type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
+<classSpec
+  xmlns="http://www.tei-c.org/ns/1.0"
+  ident="att.performed"
+  module="drama"
+  type="atts">
+  <desc
+    xml:lang="en"
+    versionDate="2026-03-03">
+    provides attributes to specify performance-based information.
+  </desc>
+  <attList>
+    <attDef
+      ident="perf"
+      usage="opt">
+      <gloss
+        xml:lang="en"
+        versionDate="2007-07-04">
+        performance
+      </gloss>
+      <gloss
+        xml:lang="ko"
+        versionDate="2007-12-20">
+        연기
+      </gloss>
+      <gloss
+        xml:lang="es"
+        versionDate="2008-04-06">
+        función
+      </gloss>
+      <gloss
+        xml:lang="fr"
+        versionDate="2008-03-30">
+        jeu
+      </gloss>
+      <gloss
+        xml:lang="it"
+        versionDate="2007-11-06">
+        rappresentazione
+      </gloss>
+      <desc
+        xml:lang="en"
+        versionDate="2026-03-03">
+        identifies the performance or performances in which this element occurred.
+      </desc>
+      <!--JT (2026-03-03): These descs are from the performance attribute formerly
+        defined on move. They are likely close to correct, but will need to be fixed slightly-->
+      <desc
+        xml:lang="ko"
+        versionDate="2007-12-20">
+        명시된 대로 이동할 때의 연기를 명시한다.
+      </desc>
+      <desc
+        xml:lang="zh-TW"
+        versionDate="2007-05-02">
+        指明這項舞台動作出現在哪些演出中。
+      </desc>
+      <desc
+        xml:lang="es"
+        versionDate="2008-04-06">
+        identifica la puesta en escena en la cual este movimiento se produjo según lo especificado.
+      </desc>
+      <desc
+        xml:lang="ja"
+        versionDate="2008-04-05">
+        当該動きの演技を示す。
+      </desc>
+      <desc
+        xml:lang="fr"
+        versionDate="2007-06-12">
+        identifie la ou les représentations au cours desquelles s'est effectué le déplacement
+        décrit.
+      </desc>
+      <desc
+        xml:lang="it"
+        versionDate="2007-01-21">
+        indica la rappresentazione o le rappresentazioni in cui il movimento è stato eseguito
+        così come specificato.
+      </desc>
+      <datatype maxOccurs="unbounded">
+        <dataRef key="teidata.pointer"/>
+      </datatype>
+      <remarks
+        xml:lang="en"
+        ident="att.performed-attr.perf-remarks"
+        versionDate="2026-07-05">
+        <p>
+          The
+          <att>perf</att>
+          attribute contains one or more pointers to a canonical description of the
+          performance, typically described by a
+          <gi>performance</gi>
+          or
+          <gi>event</gi>
+          element.
+        </p>
+      </remarks>
+    </attDef>
+  </attList>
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
  ident="att.performed"
  module="drama"
  type="atts">
  <desc
    xml:lang="en"
    versionDate="2026-03-03">
    provides attributes to specify performance-based information.
  </desc>
  <attList>
    <attDef
      ident="perf"
      usage="opt">
      <gloss
        xml:lang="en"
        versionDate="2007-07-04">
        performance
      </gloss>
      <gloss
        xml:lang="ko"
        versionDate="2007-12-20">
        연기
      </gloss>
      <gloss
        xml:lang="es"
        versionDate="2008-04-06">
        función
      </gloss>
      <gloss
        xml:lang="fr"
        versionDate="2008-03-30">
        jeu
      </gloss>
      <gloss
        xml:lang="it"
        versionDate="2007-11-06">
        rappresentazione
      </gloss>
      <desc
        xml:lang="en"
        versionDate="2026-03-03">
        identifies the performance or performances in which this element occurred.
      </desc>
      <!--JT (2026-03-03): These descs are from the performance attribute formerly
        defined on move. They are likely close to correct, but will need to be fixed slightly-->
      <desc
        xml:lang="ko"
        versionDate="2007-12-20">
        명시된 대로 이동할 때의 연기를 명시한다.
      </desc>
      <desc
        xml:lang="zh-TW"
        versionDate="2007-05-02">
        指明這項舞台動作出現在哪些演出中。
      </desc>
      <desc
        xml:lang="es"
        versionDate="2008-04-06">
        identifica la puesta en escena en la cual este movimiento se produjo según lo especificado.
      </desc>
      <desc
        xml:lang="ja"
        versionDate="2008-04-05">
        当該動きの演技を示す。
      </desc>
      <desc
        xml:lang="fr"
        versionDate="2007-06-12">
        identifie la ou les représentations au cours desquelles s'est effectué le déplacement
        décrit.
      </desc>
      <desc
        xml:lang="it"
        versionDate="2007-01-21">
        indica la rappresentazione o le rappresentazioni in cui il movimento è stato eseguito
        così come specificato.
      </desc>
      <datatype maxOccurs="unbounded">
        <dataRef key="teidata.pointer"/>
      </datatype>
      <remarks
        xml:lang="en"
        ident="att.performed-attr.perf-remarks"
        versionDate="2026-07-05">
        <p>
          The
          <att>perf</att>
          attribute contains one or more pointers to a canonical description of the
          performance, typically described by a
          <gi>performance</gi>
          or
          <gi>event</gi>
          element.
        </p>
      </remarks>
    </attDef>
  </attList>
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
@@ -1,1 +1,45 @@
-ERROR
\ No newline at end of file
+<?xml version='1.0' encoding='UTF-8' ?>
+<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
+<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" 
+  type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
+<classSpec xmlns='http://www.tei-c.org/ns/1.0' module='drama' type='atts' ident='att.performed'>
+  <desc versionDate='2026-03-03' xml:lang='en'>provides attributes to specify performance-based information.</desc>
+  <attList>
+    <attDef ident='perf' usage='opt'>
+      <gloss versionDate='2007-07-04' xml:lang='en'>performance</gloss>
+      <gloss versionDate='2007-12-20' xml:lang='ko'>연기</gloss>
+      <gloss versionDate='2008-04-06' xml:lang='es'>función</gloss>
+      <gloss versionDate='2008-03-30' xml:lang='fr'>jeu</gloss>
+      <gloss versionDate='2007-11-06' xml:lang='it'>rappresentazione</gloss>
+      <desc
+        versionDate='2026-03-03'
+        xml:lang='en'
+      >identifies the performance or performances in which this element occurred.</desc>
+      <!--JT (2026-03-03): These descs are from the performance attribute formerly
+        defined on move. They are likely close to correct, but will need to be fixed slightly-->
+      <desc versionDate='2007-12-20' xml:lang='ko'>명시된 대로 이동할 때의 연기를 명시한다.</desc>
+      <desc versionDate='2007-05-02' xml:lang='zh-TW'>指明這項舞台動作出現在哪些演出中。</desc>
+      <desc
+        versionDate='2008-04-06'
+        xml:lang='es'
+      >identifica la puesta en escena en la cual este movimiento se produjo según lo especificado.</desc>
+      <desc versionDate='2008-04-05' xml:lang='ja'>当該動きの演技を示す。</desc>
+      <desc
+        versionDate='2007-06-12'
+        xml:lang='fr'
+      >identifie la ou les représentations au cours desquelles s'est effectué le déplacement décrit.</desc>
+      <desc
+        versionDate='2007-01-21'
+        xml:lang='it'
+      >indica la rappresentazione o le rappresentazioni in cui il movimento è stato eseguito così come specificato.</desc>
+      <datatype maxOccurs='unbounded'>
+        <dataRef key='teidata.pointer' />
+      </datatype>
+      <remarks versionDate='2026-07-05' ident='att.performed-attr.perf-remarks' xml:lang='en'>
+        <p>The <att
+        >perf</att> attribute contains one or more pointers to a canonical description of the performance, typically described by a <gi
+        >performance</gi> or <gi>event</gi> element.</p>
+      </remarks>
+    </attDef>
+  </attList>
+</classSpec>

`````

### Actual (oxfmt)

`````xml
<?xml version='1.0' encoding='UTF-8' ?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" 
  type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<classSpec xmlns='http://www.tei-c.org/ns/1.0' module='drama' type='atts' ident='att.performed'>
  <desc versionDate='2026-03-03' xml:lang='en'>provides attributes to specify performance-based information.</desc>
  <attList>
    <attDef ident='perf' usage='opt'>
      <gloss versionDate='2007-07-04' xml:lang='en'>performance</gloss>
      <gloss versionDate='2007-12-20' xml:lang='ko'>연기</gloss>
      <gloss versionDate='2008-04-06' xml:lang='es'>función</gloss>
      <gloss versionDate='2008-03-30' xml:lang='fr'>jeu</gloss>
      <gloss versionDate='2007-11-06' xml:lang='it'>rappresentazione</gloss>
      <desc
        versionDate='2026-03-03'
        xml:lang='en'
      >identifies the performance or performances in which this element occurred.</desc>
      <!--JT (2026-03-03): These descs are from the performance attribute formerly
        defined on move. They are likely close to correct, but will need to be fixed slightly-->
      <desc versionDate='2007-12-20' xml:lang='ko'>명시된 대로 이동할 때의 연기를 명시한다.</desc>
      <desc versionDate='2007-05-02' xml:lang='zh-TW'>指明這項舞台動作出現在哪些演出中。</desc>
      <desc
        versionDate='2008-04-06'
        xml:lang='es'
      >identifica la puesta en escena en la cual este movimiento se produjo según lo especificado.</desc>
      <desc versionDate='2008-04-05' xml:lang='ja'>当該動きの演技を示す。</desc>
      <desc
        versionDate='2007-06-12'
        xml:lang='fr'
      >identifie la ou les représentations au cours desquelles s'est effectué le déplacement décrit.</desc>
      <desc
        versionDate='2007-01-21'
        xml:lang='it'
      >indica la rappresentazione o le rappresentazioni in cui il movimento è stato eseguito così come specificato.</desc>
      <datatype maxOccurs='unbounded'>
        <dataRef key='teidata.pointer' />
      </datatype>
      <remarks versionDate='2026-07-05' ident='att.performed-attr.perf-remarks' xml:lang='en'>
        <p>The <att
        >perf</att> attribute contains one or more pointers to a canonical description of the performance, typically described by a <gi
        >performance</gi> or <gi>event</gi> element.</p>
      </remarks>
    </attDef>
  </attList>
</classSpec>

`````

### Expected (prettier)

`````xml
ERROR
`````
