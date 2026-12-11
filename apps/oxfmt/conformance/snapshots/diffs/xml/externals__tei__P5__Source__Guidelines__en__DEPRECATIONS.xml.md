# externals/tei/P5/Source/Guidelines/en/DEPRECATIONS.xml

## Option 2

`````json
{"printWidth":100,"xmlWhitespaceSensitivity":"ignore","xmlQuoteAttributes":"double","xmlSortAttributesByKey":true,"xmlSelfClosingSpace":false,"bracketSameLine":true,"singleAttributePerLine":true}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -9,9 +9,11 @@
   <p>
     This appendix provides a partial list of items (elements,
   attributes, attribute values, datatypes etc.) which are deprecated
   in this revision of the TEI Guidelines (revision
-    <?insert revision?> of TEI P5 <?insert version?>
+    <?insert revision?>
+    of TEI P5
+    <?insert version?>
     ).
   </p>
   <div>
     <head>Items Scheduled to be Removed</head>

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" encoding="UTF-8"?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<div
  xmlns="http://www.tei-c.org/ns/1.0"
  xml:id="DEPRECATIONS"
  type="div1">
  <head>Deprecations</head>
  <p>
    This appendix provides a partial list of items (elements,
  attributes, attribute values, datatypes etc.) which are deprecated
  in this revision of the TEI Guidelines (revision
    <?insert revision?>
    of TEI P5
    <?insert version?>
    ).
  </p>
  <div>
    <head>Items Scheduled to be Removed</head>
    <divGen type="deprecationcat"/>
  </div>
  <div>
    <head>Item Scheduled to become Required</head>
    <list>
      <item>
        The
        <att>ident</att>
        attribute of the
        <gi>remarks</gi>
        element will be required after 2027-06-01.
      </item>
    </list>
  </div>
</div>

`````

### Expected (prettier)

`````xml
<?xml version="1.0" encoding="UTF-8"?>
<!-- © TEI Consortium. Dual-licensed under CC-by and BSD2 licenses; see the file COPYING.txt for details. -->
<?xml-model href="https://jenkins.tei-c.org/job/TEIP5-dev/lastSuccessfulBuild/artifact/P5/release/xml/tei/odd/p5.nvdl" type="application/xml" schematypens="http://purl.oclc.org/dsdl/nvdl/ns/structure/1.0"?>
<div
  xmlns="http://www.tei-c.org/ns/1.0"
  xml:id="DEPRECATIONS"
  type="div1">
  <head>Deprecations</head>
  <p>
    This appendix provides a partial list of items (elements,
  attributes, attribute values, datatypes etc.) which are deprecated
  in this revision of the TEI Guidelines (revision
    <?insert revision?> of TEI P5 <?insert version?>
    ).
  </p>
  <div>
    <head>Items Scheduled to be Removed</head>
    <divGen type="deprecationcat"/>
  </div>
  <div>
    <head>Item Scheduled to become Required</head>
    <list>
      <item>
        The
        <att>ident</att>
        attribute of the
        <gi>remarks</gi>
        element will be required after 2027-06-01.
      </item>
    </list>
  </div>
</div>

`````
