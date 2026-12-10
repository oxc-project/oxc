# externals/tei/P5/Test/testbare.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,23 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE TEI SYSTEM "testbare.dtd" []>
+<TEI xmlns="http://www.tei-c.org/ns/1.0">
+  <teiHeader>
+    <fileDesc>
+      <titleStmt>
+        <title><!-- supply a title --></title>
+      </titleStmt>
+      <publicationStmt>
+        <p><!-- supply publication information--> </p>
+      </publicationStmt>
+      <sourceDesc>
+<p>Only p is permitted</p>
+
+      </sourceDesc>
+    </fileDesc>
+  </teiHeader>
+  <text>
+<front />    <body>
+<div><p>
+      <!-- the text. possibly a <p> or two? -->
+</p>   </div> </body>
+  </text>
+</TEI>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE TEI SYSTEM "testbare.dtd" []>
<TEI xmlns="http://www.tei-c.org/ns/1.0">
  <teiHeader>
    <fileDesc>
      <titleStmt>
        <title><!-- supply a title --></title>
      </titleStmt>
      <publicationStmt>
        <p><!-- supply publication information--> </p>
      </publicationStmt>
      <sourceDesc>
<p>Only p is permitted</p>

      </sourceDesc>
    </fileDesc>
  </teiHeader>
  <text>
<front />    <body>
<div><p>
      <!-- the text. possibly a <p> or two? -->
</p>   </div> </body>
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
@@ -1,1 +1,30 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE TEI SYSTEM "testbare.dtd" []>
+<TEI xmlns="http://www.tei-c.org/ns/1.0">
+  <teiHeader>
+    <fileDesc>
+      <titleStmt>
+        <title>
+          <!-- supply a title -->
+        </title>
+      </titleStmt>
+      <publicationStmt>
+        <p>
+          <!-- supply publication information-->
+        </p>
+      </publicationStmt>
+      <sourceDesc>
+        <p>Only p is permitted</p>
+      </sourceDesc>
+    </fileDesc>
+  </teiHeader>
+  <text>
+    <front/>
+    <body>
+      <div>
+        <p>
+          <!-- the text. possibly a <p> or two? -->
+        </p>
+      </div>
+    </body>
+  </text>
+</TEI>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE TEI SYSTEM "testbare.dtd" []>
<TEI xmlns="http://www.tei-c.org/ns/1.0">
  <teiHeader>
    <fileDesc>
      <titleStmt>
        <title>
          <!-- supply a title -->
        </title>
      </titleStmt>
      <publicationStmt>
        <p>
          <!-- supply publication information-->
        </p>
      </publicationStmt>
      <sourceDesc>
        <p>Only p is permitted</p>
      </sourceDesc>
    </fileDesc>
  </teiHeader>
  <text>
    <front/>
    <body>
      <div>
        <p>
          <!-- the text. possibly a <p> or two? -->
        </p>
      </div>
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
@@ -1,1 +1,30 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE TEI SYSTEM "testbare.dtd" []>
+<TEI xmlns='http://www.tei-c.org/ns/1.0'>
+  <teiHeader>
+    <fileDesc>
+      <titleStmt>
+        <title>
+          <!-- supply a title -->
+        </title>
+      </titleStmt>
+      <publicationStmt>
+        <p>
+          <!-- supply publication information-->
+        </p>
+      </publicationStmt>
+      <sourceDesc>
+        <p>Only p is permitted</p>
+      </sourceDesc>
+    </fileDesc>
+  </teiHeader>
+  <text>
+    <front />
+    <body>
+      <div>
+        <p>
+          <!-- the text. possibly a <p> or two? -->
+        </p>
+      </div>
+    </body>
+  </text>
+</TEI>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE TEI SYSTEM "testbare.dtd" []>
<TEI xmlns='http://www.tei-c.org/ns/1.0'>
  <teiHeader>
    <fileDesc>
      <titleStmt>
        <title>
          <!-- supply a title -->
        </title>
      </titleStmt>
      <publicationStmt>
        <p>
          <!-- supply publication information-->
        </p>
      </publicationStmt>
      <sourceDesc>
        <p>Only p is permitted</p>
      </sourceDesc>
    </fileDesc>
  </teiHeader>
  <text>
    <front />
    <body>
      <div>
        <p>
          <!-- the text. possibly a <p> or two? -->
        </p>
      </div>
    </body>
  </text>
</TEI>

`````

### Expected (prettier)

`````xml
ERROR
`````
