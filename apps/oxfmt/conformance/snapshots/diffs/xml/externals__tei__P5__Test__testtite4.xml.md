# externals/tei/P5/Test/testtite4.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,37 @@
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
+	<item><b>bold, with
+	<foreign>qualcuno differente</foreign></b></item>
+	<item><i>italic,
+	with <foreign>qualcuno differente</foreign></i></item>
+	<item><smcap>small
+	caps, with <foreign>qualcuno differente</foreign></smcap></item>
+	<item><ul>small
+	caps, with <foreign>qualcuno differente</foreign></ul></item>
+	<item>
+	<sup>superscript, with <foreign>qualcuno differente</foreign></sup></item>
+	<item>
+	<sub>subscript, with <foreign>qualcuno differente</foreign></sub></item>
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
	<item><b>bold, with
	<foreign>qualcuno differente</foreign></b></item>
	<item><i>italic,
	with <foreign>qualcuno differente</foreign></i></item>
	<item><smcap>small
	caps, with <foreign>qualcuno differente</foreign></smcap></item>
	<item><ul>small
	caps, with <foreign>qualcuno differente</foreign></ul></item>
	<item>
	<sup>superscript, with <foreign>qualcuno differente</foreign></sup></item>
	<item>
	<sub>subscript, with <foreign>qualcuno differente</foreign></sub></item>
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
+          <b>
+            bold, with
+            <foreign>qualcuno differente</foreign>
+          </b>
+        </item>
+        <item>
+          <i>
+            italic,
+	with
+            <foreign>qualcuno differente</foreign>
+          </i>
+        </item>
+        <item>
+          <smcap>
+            small
+	caps, with
+            <foreign>qualcuno differente</foreign>
+          </smcap>
+        </item>
+        <item>
+          <ul>
+            small
+	caps, with
+            <foreign>qualcuno differente</foreign>
+          </ul>
+        </item>
+        <item>
+          <sup>
+            superscript, with
+            <foreign>qualcuno differente</foreign>
+          </sup>
+        </item>
+        <item>
+          <sub>
+            subscript, with
+            <foreign>qualcuno differente</foreign>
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
          <b>
            bold, with
            <foreign>qualcuno differente</foreign>
          </b>
        </item>
        <item>
          <i>
            italic,
	with
            <foreign>qualcuno differente</foreign>
          </i>
        </item>
        <item>
          <smcap>
            small
	caps, with
            <foreign>qualcuno differente</foreign>
          </smcap>
        </item>
        <item>
          <ul>
            small
	caps, with
            <foreign>qualcuno differente</foreign>
          </ul>
        </item>
        <item>
          <sup>
            superscript, with
            <foreign>qualcuno differente</foreign>
          </sup>
        </item>
        <item>
          <sub>
            subscript, with
            <foreign>qualcuno differente</foreign>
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
@@ -1,1 +1,47 @@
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
+          <b>bold, with
+	<foreign>qualcuno differente</foreign></b>
+        </item>
+        <item>
+          <i>italic,
+	with <foreign>qualcuno differente</foreign></i>
+        </item>
+        <item>
+          <smcap>small
+	caps, with <foreign>qualcuno differente</foreign></smcap>
+        </item>
+        <item>
+          <ul>small
+	caps, with <foreign>qualcuno differente</foreign></ul>
+        </item>
+        <item>
+          <sup>superscript, with <foreign>qualcuno differente</foreign></sup>
+        </item>
+        <item>
+          <sub>subscript, with <foreign>qualcuno differente</foreign></sub>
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
          <b>bold, with
	<foreign>qualcuno differente</foreign></b>
        </item>
        <item>
          <i>italic,
	with <foreign>qualcuno differente</foreign></i>
        </item>
        <item>
          <smcap>small
	caps, with <foreign>qualcuno differente</foreign></smcap>
        </item>
        <item>
          <ul>small
	caps, with <foreign>qualcuno differente</foreign></ul>
        </item>
        <item>
          <sup>superscript, with <foreign>qualcuno differente</foreign></sup>
        </item>
        <item>
          <sub>subscript, with <foreign>qualcuno differente</foreign></sub>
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
