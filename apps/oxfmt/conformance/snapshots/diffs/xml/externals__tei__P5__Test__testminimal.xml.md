# externals/tei/P5/Test/testminimal.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,41 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE TEI SYSTEM "../DTD/tei.dtd" [
+<!ENTITY % TEI.XML "INCLUDE">
+<!ENTITY % TEI.header "INCLUDE">
+<!ENTITY % TEI.core "INCLUDE">
+<!ENTITY % TEI.textstructure "INCLUDE">
+<!ATTLIST TEI xsi:schemaLocation CDATA #IMPLIED>
+]>
+<TEI xmlns="http://www.tei-c.org/ns/1.0">
+  <teiHeader>
+    <fileDesc>
+      <titleStmt>
+        <title>The title</title>
+      </titleStmt>
+      <editionStmt>
+        <p />
+      </editionStmt>
+      <publicationStmt>
+        <p />
+      </publicationStmt>
+      <sourceDesc>
+        <p />
+      </sourceDesc>
+    </fileDesc>
+  </teiHeader>
+  <text>
+    <body>
+      <div1>
+        <head>Section heading</head>
+        <p xml:id="p1">the words</p>
+        <p xml:id="p2" xml:lang="is">the words</p>
+        <div2>
+          <head>subsection heading</head>
+          <p>hello</p>
+          <pb n="1" />
+          <pb n="2" />
+          <p />
+        </div2>
+      </div1>
+    </body>
+  </text>
+</TEI>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE TEI SYSTEM "../DTD/tei.dtd" [
<!ENTITY % TEI.XML "INCLUDE">
<!ENTITY % TEI.header "INCLUDE">
<!ENTITY % TEI.core "INCLUDE">
<!ENTITY % TEI.textstructure "INCLUDE">
<!ATTLIST TEI xsi:schemaLocation CDATA #IMPLIED>
]>
<TEI xmlns="http://www.tei-c.org/ns/1.0">
  <teiHeader>
    <fileDesc>
      <titleStmt>
        <title>The title</title>
      </titleStmt>
      <editionStmt>
        <p />
      </editionStmt>
      <publicationStmt>
        <p />
      </publicationStmt>
      <sourceDesc>
        <p />
      </sourceDesc>
    </fileDesc>
  </teiHeader>
  <text>
    <body>
      <div1>
        <head>Section heading</head>
        <p xml:id="p1">the words</p>
        <p xml:id="p2" xml:lang="is">the words</p>
        <div2>
          <head>subsection heading</head>
          <p>hello</p>
          <pb n="1" />
          <pb n="2" />
          <p />
        </div2>
      </div1>
    </body>
  </text>
</TEI>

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
@@ -1,1 +1,45 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE TEI SYSTEM "../DTD/tei.dtd" [
+<!ENTITY % TEI.XML "INCLUDE">
+<!ENTITY % TEI.header "INCLUDE">
+<!ENTITY % TEI.core "INCLUDE">
+<!ENTITY % TEI.textstructure "INCLUDE">
+<!ATTLIST TEI xsi:schemaLocation CDATA #IMPLIED>
+]>
+<TEI xmlns="http://www.tei-c.org/ns/1.0">
+  <teiHeader>
+    <fileDesc>
+      <titleStmt>
+        <title>The title</title>
+      </titleStmt>
+      <editionStmt>
+        <p/>
+      </editionStmt>
+      <publicationStmt>
+        <p/>
+      </publicationStmt>
+      <sourceDesc>
+        <p/>
+      </sourceDesc>
+    </fileDesc>
+  </teiHeader>
+  <text>
+    <body>
+      <div1>
+        <head>Section heading</head>
+        <p xml:id="p1">the words</p>
+        <p
+          xml:id="p2"
+          xml:lang="is">
+          the words
+        </p>
+        <div2>
+          <head>subsection heading</head>
+          <p>hello</p>
+          <pb n="1"/>
+          <pb n="2"/>
+          <p/>
+        </div2>
+      </div1>
+    </body>
+  </text>
+</TEI>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE TEI SYSTEM "../DTD/tei.dtd" [
<!ENTITY % TEI.XML "INCLUDE">
<!ENTITY % TEI.header "INCLUDE">
<!ENTITY % TEI.core "INCLUDE">
<!ENTITY % TEI.textstructure "INCLUDE">
<!ATTLIST TEI xsi:schemaLocation CDATA #IMPLIED>
]>
<TEI xmlns="http://www.tei-c.org/ns/1.0">
  <teiHeader>
    <fileDesc>
      <titleStmt>
        <title>The title</title>
      </titleStmt>
      <editionStmt>
        <p/>
      </editionStmt>
      <publicationStmt>
        <p/>
      </publicationStmt>
      <sourceDesc>
        <p/>
      </sourceDesc>
    </fileDesc>
  </teiHeader>
  <text>
    <body>
      <div1>
        <head>Section heading</head>
        <p xml:id="p1">the words</p>
        <p
          xml:id="p2"
          xml:lang="is">
          the words
        </p>
        <div2>
          <head>subsection heading</head>
          <p>hello</p>
          <pb n="1"/>
          <pb n="2"/>
          <p/>
        </div2>
      </div1>
    </body>
  </text>
</TEI>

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
@@ -1,1 +1,41 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE TEI SYSTEM "../DTD/tei.dtd" [
+<!ENTITY % TEI.XML "INCLUDE">
+<!ENTITY % TEI.header "INCLUDE">
+<!ENTITY % TEI.core "INCLUDE">
+<!ENTITY % TEI.textstructure "INCLUDE">
+<!ATTLIST TEI xsi:schemaLocation CDATA #IMPLIED>
+]>
+<TEI xmlns='http://www.tei-c.org/ns/1.0'>
+  <teiHeader>
+    <fileDesc>
+      <titleStmt>
+        <title>The title</title>
+      </titleStmt>
+      <editionStmt>
+        <p />
+      </editionStmt>
+      <publicationStmt>
+        <p />
+      </publicationStmt>
+      <sourceDesc>
+        <p />
+      </sourceDesc>
+    </fileDesc>
+  </teiHeader>
+  <text>
+    <body>
+      <div1>
+        <head>Section heading</head>
+        <p xml:id='p1'>the words</p>
+        <p xml:id='p2' xml:lang='is'>the words</p>
+        <div2>
+          <head>subsection heading</head>
+          <p>hello</p>
+          <pb n='1' />
+          <pb n='2' />
+          <p />
+        </div2>
+      </div1>
+    </body>
+  </text>
+</TEI>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE TEI SYSTEM "../DTD/tei.dtd" [
<!ENTITY % TEI.XML "INCLUDE">
<!ENTITY % TEI.header "INCLUDE">
<!ENTITY % TEI.core "INCLUDE">
<!ENTITY % TEI.textstructure "INCLUDE">
<!ATTLIST TEI xsi:schemaLocation CDATA #IMPLIED>
]>
<TEI xmlns='http://www.tei-c.org/ns/1.0'>
  <teiHeader>
    <fileDesc>
      <titleStmt>
        <title>The title</title>
      </titleStmt>
      <editionStmt>
        <p />
      </editionStmt>
      <publicationStmt>
        <p />
      </publicationStmt>
      <sourceDesc>
        <p />
      </sourceDesc>
    </fileDesc>
  </teiHeader>
  <text>
    <body>
      <div1>
        <head>Section heading</head>
        <p xml:id='p1'>the words</p>
        <p xml:id='p2' xml:lang='is'>the words</p>
        <div2>
          <head>subsection heading</head>
          <p>hello</p>
          <pb n='1' />
          <pb n='2' />
          <p />
        </div2>
      </div1>
    </body>
  </text>
</TEI>

`````

### Expected (prettier)

`````xml
ERROR
`````
