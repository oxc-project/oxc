# externals/tei/P5/Source/Guidelines/en/REF-ATTRIBUTES.xml

## Option 2

`````json
{"printWidth":100,"xmlWhitespaceSensitivity":"ignore","xmlQuoteAttributes":"double","xmlSortAttributesByKey":true,"xmlSelfClosingSpace":false,"bracketSameLine":true,"singleAttributePerLine":true}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -10,9 +10,13 @@
     <head>About the Attributes Appendix</head>
     <p>
       This appendix gives you a list of attributes and links to the reference pages for the elements
       on which they appear. There are
-      <?insert totalAttributes?> distinctly-named attributes in revision <?insert revision?> of TEI P5 <?insert version?>
+      <?insert totalAttributes?>
+      distinctly-named attributes in revision
+      <?insert revision?>
+      of TEI P5
+      <?insert version?>
       of the TEI Guidelines.
     </p>
   </div>
 

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" encoding="UTF-8"?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<div
  xmlns="http://www.tei-c.org/ns/1.0"
  xml:id="REF-ATTS"
  type="div1">
  <head>Attributes</head>
  <div>
    <head>About the Attributes Appendix</head>
    <p>
      This appendix gives you a list of attributes and links to the reference pages for the elements
      on which they appear. There are
      <?insert totalAttributes?>
      distinctly-named attributes in revision
      <?insert revision?>
      of TEI P5
      <?insert version?>
      of the TEI Guidelines.
    </p>
  </div>

  <divGen type="attcat"/>
</div>

`````

### Expected (prettier)

`````xml
<?xml version="1.0" encoding="UTF-8"?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<div
  xmlns="http://www.tei-c.org/ns/1.0"
  xml:id="REF-ATTS"
  type="div1">
  <head>Attributes</head>
  <div>
    <head>About the Attributes Appendix</head>
    <p>
      This appendix gives you a list of attributes and links to the reference pages for the elements
      on which they appear. There are
      <?insert totalAttributes?> distinctly-named attributes in revision <?insert revision?> of TEI P5 <?insert version?>
      of the TEI Guidelines.
    </p>
  </div>

  <divGen type="attcat"/>
</div>

`````
