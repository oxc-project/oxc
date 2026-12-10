# externals/tei/P5/Source/Guidelines/en/REF-ELEMENTS.xml

## Option 2

`````json
{"printWidth":100,"xmlWhitespaceSensitivity":"ignore","xmlQuoteAttributes":"double","xmlSortAttributesByKey":true,"xmlSelfClosingSpace":false,"bracketSameLine":true,"singleAttributePerLine":true}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -10,9 +10,11 @@
     <head>About the Elements Appendix</head>
     <p>
       This appendix gives you links to reference pages for all elements in the TEI Guidelines. 
 			There are
-      <?insert totalElements?> TEI elements in revision <?insert revision?>
+      <?insert totalElements?>
+      TEI elements in revision
+      <?insert revision?>
       of 
 			TEI P5
       <?insert version?>
       of the TEI Guidelines.

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" encoding="UTF-8"?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<div
  xmlns="http://www.tei-c.org/ns/1.0"
  xml:id="REF-ELEMENTS"
  type="div1">
  <head>Elements</head>
  <div>
    <head>About the Elements Appendix</head>
    <p>
      This appendix gives you links to reference pages for all elements in the TEI Guidelines. 
			There are
      <?insert totalElements?>
      TEI elements in revision
      <?insert revision?>
      of 
			TEI P5
      <?insert version?>
      of the TEI Guidelines.
    </p>
    <p>
      The elements listed here are in the TEI Namespace:
      <name>http://www.tei-c.org/ns/1.0</name>
      unless otherwise noted on that element's reference page.
    </p>
  </div>
  <divGen type="elementcat"/>
</div>

`````

### Expected (prettier)

`````xml
<?xml version="1.0" encoding="UTF-8"?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<div
  xmlns="http://www.tei-c.org/ns/1.0"
  xml:id="REF-ELEMENTS"
  type="div1">
  <head>Elements</head>
  <div>
    <head>About the Elements Appendix</head>
    <p>
      This appendix gives you links to reference pages for all elements in the TEI Guidelines. 
			There are
      <?insert totalElements?> TEI elements in revision <?insert revision?>
      of 
			TEI P5
      <?insert version?>
      of the TEI Guidelines.
    </p>
    <p>
      The elements listed here are in the TEI Namespace:
      <name>http://www.tei-c.org/ns/1.0</name>
      unless otherwise noted on that element's reference page.
    </p>
  </div>
  <divGen type="elementcat"/>
</div>

`````
