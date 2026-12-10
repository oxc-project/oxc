# externals/tei/P5/Source/Specs/model.lexicalRefinement.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,20 @@
-ERROR
\ No newline at end of file
+<?xml version="1.0" encoding="UTF-8" ?>
+<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
+<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" 
+  type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
+<classSpec
+  xmlns="http://www.tei-c.org/ns/1.0"
+  module="dictionaries"
+  type="model"
+  ident="model.lexicalRefinement"
+>
+  <desc
+    versionDate="2013-01-11"
+    xml:lang="en"
+  >elements adding further precision to the lexico-grammatical information
+    provided for a dictionary entry.</desc>
+  <classes>
+    
+    <memberOf key="model.gramPart" />
+  </classes>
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
  module="dictionaries"
  type="model"
  ident="model.lexicalRefinement"
>
  <desc
    versionDate="2013-01-11"
    xml:lang="en"
  >elements adding further precision to the lexico-grammatical information
    provided for a dictionary entry.</desc>
  <classes>
    
    <memberOf key="model.gramPart" />
  </classes>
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
@@ -1,1 +1,19 @@
-ERROR
\ No newline at end of file
+<?xml version="1.0" encoding="UTF-8"?>
+<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
+<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" 
+  type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
+<classSpec
+  xmlns="http://www.tei-c.org/ns/1.0"
+  ident="model.lexicalRefinement"
+  module="dictionaries"
+  type="model">
+  <desc
+    xml:lang="en"
+    versionDate="2013-01-11">
+    elements adding further precision to the lexico-grammatical information
+    provided for a dictionary entry.
+  </desc>
+  <classes>
+    <memberOf key="model.gramPart"/>
+  </classes>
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
  ident="model.lexicalRefinement"
  module="dictionaries"
  type="model">
  <desc
    xml:lang="en"
    versionDate="2013-01-11">
    elements adding further precision to the lexico-grammatical information
    provided for a dictionary entry.
  </desc>
  <classes>
    <memberOf key="model.gramPart"/>
  </classes>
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
@@ -1,1 +1,11 @@
-ERROR
\ No newline at end of file
+<?xml version='1.0' encoding='UTF-8' ?>
+<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
+<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" 
+  type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
+<classSpec xmlns='http://www.tei-c.org/ns/1.0' module='dictionaries' type='model' ident='model.lexicalRefinement'>
+  <desc versionDate='2013-01-11' xml:lang='en'>elements adding further precision to the lexico-grammatical information
+    provided for a dictionary entry.</desc>
+  <classes>
+    <memberOf key='model.gramPart' />
+  </classes>
+</classSpec>

`````

### Actual (oxfmt)

`````xml
<?xml version='1.0' encoding='UTF-8' ?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" 
  type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<classSpec xmlns='http://www.tei-c.org/ns/1.0' module='dictionaries' type='model' ident='model.lexicalRefinement'>
  <desc versionDate='2013-01-11' xml:lang='en'>elements adding further precision to the lexico-grammatical information
    provided for a dictionary entry.</desc>
  <classes>
    <memberOf key='model.gramPart' />
  </classes>
</classSpec>

`````

### Expected (prettier)

`````xml
ERROR
`````
