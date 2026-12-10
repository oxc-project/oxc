# externals/tei/P5/Test/testtite5.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,49 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE TEI SYSTEM "testtite.dtd" []>
+<TEI>
+  <teiHeader>
+    <fileDesc>
+      <titleStmt>
+	<title>The title</title>
+      </titleStmt>
+      <editionStmt>
+	<p />
+      </editionStmt>
+      <publicationStmt>
+	<p />
+      </publicationStmt>
+      <sourceDesc>
+	<p />
+      </sourceDesc>
+    </fileDesc>
+  </teiHeader>
+  <text>
+    <body>
+      <list>
+	<item> <b xmlns="http://www.tei-c.org/ns/tite/1.0">bold, with
+	<foreign
+              xmlns="http://www.tei-c.org/ns/1.0"
+            >qualcuno differente</foreign></b></item>
+	<item> <i xmlns="http://www.tei-c.org/ns/tite/1.0">italic,
+	with <foreign
+              xmlns="http://www.tei-c.org/ns/1.0"
+            >qualcuno differente</foreign></i></item>
+	<item> <smcap xmlns="http://www.tei-c.org/ns/tite/1.0">small
+	caps, with <foreign
+              xmlns="http://www.tei-c.org/ns/1.0"
+            >qualcuno differente</foreign></smcap></item>
+	<item> <ul xmlns="http://www.tei-c.org/ns/tite/1.0">small
+	caps, with <foreign
+              xmlns="http://www.tei-c.org/ns/1.0"
+            >qualcuno differente</foreign></ul></item>
+	<item>
+	<sup xmlns="http://www.tei-c.org/ns/tite/1.0">superscript, with <foreign
+              xmlns="http://www.tei-c.org/ns/1.0"
+            >qualcuno differente</foreign></sup></item>
+	<item>
+	<sub xmlns="http://www.tei-c.org/ns/tite/1.0">subscript, with <foreign
+              xmlns="http://www.tei-c.org/ns/1.0"
+            >qualcuno differente</foreign></sub></item>
+      </list>
+    </body>
+  </text>
+</TEI>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE TEI SYSTEM "testtite.dtd" []>
<TEI>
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
      <list>
	<item> <b xmlns="http://www.tei-c.org/ns/tite/1.0">bold, with
	<foreign
              xmlns="http://www.tei-c.org/ns/1.0"
            >qualcuno differente</foreign></b></item>
	<item> <i xmlns="http://www.tei-c.org/ns/tite/1.0">italic,
	with <foreign
              xmlns="http://www.tei-c.org/ns/1.0"
            >qualcuno differente</foreign></i></item>
	<item> <smcap xmlns="http://www.tei-c.org/ns/tite/1.0">small
	caps, with <foreign
              xmlns="http://www.tei-c.org/ns/1.0"
            >qualcuno differente</foreign></smcap></item>
	<item> <ul xmlns="http://www.tei-c.org/ns/tite/1.0">small
	caps, with <foreign
              xmlns="http://www.tei-c.org/ns/1.0"
            >qualcuno differente</foreign></ul></item>
	<item>
	<sup xmlns="http://www.tei-c.org/ns/tite/1.0">superscript, with <foreign
              xmlns="http://www.tei-c.org/ns/1.0"
            >qualcuno differente</foreign></sup></item>
	<item>
	<sub xmlns="http://www.tei-c.org/ns/tite/1.0">subscript, with <foreign
              xmlns="http://www.tei-c.org/ns/1.0"
            >qualcuno differente</foreign></sub></item>
      </list>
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
@@ -1,1 +1,64 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE TEI SYSTEM "testtite.dtd" []>
+<TEI>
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
+      <list>
+        <item>
+          <b xmlns="http://www.tei-c.org/ns/tite/1.0">
+            bold, with
+            <foreign xmlns="http://www.tei-c.org/ns/1.0">qualcuno differente</foreign>
+          </b>
+        </item>
+        <item>
+          <i xmlns="http://www.tei-c.org/ns/tite/1.0">
+            italic,
+	with
+            <foreign xmlns="http://www.tei-c.org/ns/1.0">qualcuno differente</foreign>
+          </i>
+        </item>
+        <item>
+          <smcap xmlns="http://www.tei-c.org/ns/tite/1.0">
+            small
+	caps, with
+            <foreign xmlns="http://www.tei-c.org/ns/1.0">qualcuno differente</foreign>
+          </smcap>
+        </item>
+        <item>
+          <ul xmlns="http://www.tei-c.org/ns/tite/1.0">
+            small
+	caps, with
+            <foreign xmlns="http://www.tei-c.org/ns/1.0">qualcuno differente</foreign>
+          </ul>
+        </item>
+        <item>
+          <sup xmlns="http://www.tei-c.org/ns/tite/1.0">
+            superscript, with
+            <foreign xmlns="http://www.tei-c.org/ns/1.0">qualcuno differente</foreign>
+          </sup>
+        </item>
+        <item>
+          <sub xmlns="http://www.tei-c.org/ns/tite/1.0">
+            subscript, with
+            <foreign xmlns="http://www.tei-c.org/ns/1.0">qualcuno differente</foreign>
+          </sub>
+        </item>
+      </list>
+    </body>
+  </text>
+</TEI>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE TEI SYSTEM "testtite.dtd" []>
<TEI>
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
      <list>
        <item>
          <b xmlns="http://www.tei-c.org/ns/tite/1.0">
            bold, with
            <foreign xmlns="http://www.tei-c.org/ns/1.0">qualcuno differente</foreign>
          </b>
        </item>
        <item>
          <i xmlns="http://www.tei-c.org/ns/tite/1.0">
            italic,
	with
            <foreign xmlns="http://www.tei-c.org/ns/1.0">qualcuno differente</foreign>
          </i>
        </item>
        <item>
          <smcap xmlns="http://www.tei-c.org/ns/tite/1.0">
            small
	caps, with
            <foreign xmlns="http://www.tei-c.org/ns/1.0">qualcuno differente</foreign>
          </smcap>
        </item>
        <item>
          <ul xmlns="http://www.tei-c.org/ns/tite/1.0">
            small
	caps, with
            <foreign xmlns="http://www.tei-c.org/ns/1.0">qualcuno differente</foreign>
          </ul>
        </item>
        <item>
          <sup xmlns="http://www.tei-c.org/ns/tite/1.0">
            superscript, with
            <foreign xmlns="http://www.tei-c.org/ns/1.0">qualcuno differente</foreign>
          </sup>
        </item>
        <item>
          <sub xmlns="http://www.tei-c.org/ns/tite/1.0">
            subscript, with
            <foreign xmlns="http://www.tei-c.org/ns/1.0">qualcuno differente</foreign>
          </sub>
        </item>
      </list>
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
@@ -1,1 +1,51 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE TEI SYSTEM "testtite.dtd" []>
+<TEI>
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
+      <list>
+        <item>
+          <b xmlns='http://www.tei-c.org/ns/tite/1.0'>bold, with
+	<foreign xmlns='http://www.tei-c.org/ns/1.0'>qualcuno differente</foreign></b>
+        </item>
+        <item>
+          <i xmlns='http://www.tei-c.org/ns/tite/1.0'>italic,
+	with <foreign xmlns='http://www.tei-c.org/ns/1.0'>qualcuno differente</foreign></i>
+        </item>
+        <item>
+          <smcap xmlns='http://www.tei-c.org/ns/tite/1.0'>small
+	caps, with <foreign xmlns='http://www.tei-c.org/ns/1.0'>qualcuno differente</foreign></smcap>
+        </item>
+        <item>
+          <ul xmlns='http://www.tei-c.org/ns/tite/1.0'>small
+	caps, with <foreign xmlns='http://www.tei-c.org/ns/1.0'>qualcuno differente</foreign></ul>
+        </item>
+        <item>
+          <sup xmlns='http://www.tei-c.org/ns/tite/1.0'>superscript, with <foreign
+            xmlns='http://www.tei-c.org/ns/1.0'
+          >qualcuno differente</foreign></sup>
+        </item>
+        <item>
+          <sub xmlns='http://www.tei-c.org/ns/tite/1.0'>subscript, with <foreign
+            xmlns='http://www.tei-c.org/ns/1.0'
+          >qualcuno differente</foreign></sub>
+        </item>
+      </list>
+    </body>
+  </text>
+</TEI>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE TEI SYSTEM "testtite.dtd" []>
<TEI>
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
      <list>
        <item>
          <b xmlns='http://www.tei-c.org/ns/tite/1.0'>bold, with
	<foreign xmlns='http://www.tei-c.org/ns/1.0'>qualcuno differente</foreign></b>
        </item>
        <item>
          <i xmlns='http://www.tei-c.org/ns/tite/1.0'>italic,
	with <foreign xmlns='http://www.tei-c.org/ns/1.0'>qualcuno differente</foreign></i>
        </item>
        <item>
          <smcap xmlns='http://www.tei-c.org/ns/tite/1.0'>small
	caps, with <foreign xmlns='http://www.tei-c.org/ns/1.0'>qualcuno differente</foreign></smcap>
        </item>
        <item>
          <ul xmlns='http://www.tei-c.org/ns/tite/1.0'>small
	caps, with <foreign xmlns='http://www.tei-c.org/ns/1.0'>qualcuno differente</foreign></ul>
        </item>
        <item>
          <sup xmlns='http://www.tei-c.org/ns/tite/1.0'>superscript, with <foreign
            xmlns='http://www.tei-c.org/ns/1.0'
          >qualcuno differente</foreign></sup>
        </item>
        <item>
          <sub xmlns='http://www.tei-c.org/ns/tite/1.0'>subscript, with <foreign
            xmlns='http://www.tei-c.org/ns/1.0'
          >qualcuno differente</foreign></sub>
        </item>
      </list>
    </body>
  </text>
</TEI>

`````

### Expected (prettier)

`````xml
ERROR
`````
