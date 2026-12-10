# externals/tei/P5/Test/testglobals1.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,69 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE TEI SYSTEM "testfand.dtd" []>
+<TEI xmlns="http://www.tei-c.org/ns/1.0">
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
+      <pb />
+      <opener>hello<lb /> world</opener>
+      <pb />
+      <head>Let's not get too far a head</head>
+      <lb />
+      <divGen type="foo" />
+      <pb />
+      <p>Hello world</p>
+<note n="1" />
+      <div1>
+<note n="2" />
+	<head>Section heading</head>
+	<p xml:id="p1">the words<note n="2">This note contains a <lb />
+	whatever that means</note>
+</p>
+<note n="3" />
+	<p xml:lang="is" xml:id="p2">the words</p>
+	<div2>
+	  <head>subsection heading</head>
+	  <p>hello</p><pb n="10" /><pb n="211" /><p />
+	</div2>
+      </div1>
+      <pb />
+<note n="4">And here's another floating note</note>
+      <pb />
+      <divGen type="whatever" />
+      <div1>
+	<head>notes here</head>
+	<note />
+	<note />
+      </div1>
+      <div1>
+	<div2>
+	  <div3>
+	    <div4>
+	      <div5>
+		<div6>
+		  <div7 />
+		</div6>
+	      </div5>
+	    </div4>
+	  </div3>
+	</div2>
+      </div1>
+      <closer>And so to bed</closer>
+      <pb />
+    </body>
+  </text>
+</TEI>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE TEI SYSTEM "testfand.dtd" []>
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
      <pb />
      <opener>hello<lb /> world</opener>
      <pb />
      <head>Let's not get too far a head</head>
      <lb />
      <divGen type="foo" />
      <pb />
      <p>Hello world</p>
<note n="1" />
      <div1>
<note n="2" />
	<head>Section heading</head>
	<p xml:id="p1">the words<note n="2">This note contains a <lb />
	whatever that means</note>
</p>
<note n="3" />
	<p xml:lang="is" xml:id="p2">the words</p>
	<div2>
	  <head>subsection heading</head>
	  <p>hello</p><pb n="10" /><pb n="211" /><p />
	</div2>
      </div1>
      <pb />
<note n="4">And here's another floating note</note>
      <pb />
      <divGen type="whatever" />
      <div1>
	<head>notes here</head>
	<note />
	<note />
      </div1>
      <div1>
	<div2>
	  <div3>
	    <div4>
	      <div5>
		<div6>
		  <div7 />
		</div6>
	      </div5>
	    </div4>
	  </div3>
	</div2>
      </div1>
      <closer>And so to bed</closer>
      <pb />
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
@@ -1,1 +1,85 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE TEI SYSTEM "testfand.dtd" []>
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
+      <pb/>
+      <opener>
+        hello
+        <lb/>
+        world
+      </opener>
+      <pb/>
+      <head>Let's not get too far a head</head>
+      <lb/>
+      <divGen type="foo"/>
+      <pb/>
+      <p>Hello world</p>
+      <note n="1"/>
+      <div1>
+        <note n="2"/>
+        <head>Section heading</head>
+        <p xml:id="p1">
+          the words
+          <note n="2">
+            This note contains a
+            <lb/>
+            whatever that means
+          </note>
+        </p>
+        <note n="3"/>
+        <p
+          xml:id="p2"
+          xml:lang="is">
+          the words
+        </p>
+        <div2>
+          <head>subsection heading</head>
+          <p>hello</p>
+          <pb n="10"/>
+          <pb n="211"/>
+          <p/>
+        </div2>
+      </div1>
+      <pb/>
+      <note n="4">And here's another floating note</note>
+      <pb/>
+      <divGen type="whatever"/>
+      <div1>
+        <head>notes here</head>
+        <note/>
+        <note/>
+      </div1>
+      <div1>
+        <div2>
+          <div3>
+            <div4>
+              <div5>
+                <div6>
+                  <div7/>
+                </div6>
+              </div5>
+            </div4>
+          </div3>
+        </div2>
+      </div1>
+      <closer>And so to bed</closer>
+      <pb/>
+    </body>
+  </text>
+</TEI>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE TEI SYSTEM "testfand.dtd" []>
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
      <pb/>
      <opener>
        hello
        <lb/>
        world
      </opener>
      <pb/>
      <head>Let's not get too far a head</head>
      <lb/>
      <divGen type="foo"/>
      <pb/>
      <p>Hello world</p>
      <note n="1"/>
      <div1>
        <note n="2"/>
        <head>Section heading</head>
        <p xml:id="p1">
          the words
          <note n="2">
            This note contains a
            <lb/>
            whatever that means
          </note>
        </p>
        <note n="3"/>
        <p
          xml:id="p2"
          xml:lang="is">
          the words
        </p>
        <div2>
          <head>subsection heading</head>
          <p>hello</p>
          <pb n="10"/>
          <pb n="211"/>
          <p/>
        </div2>
      </div1>
      <pb/>
      <note n="4">And here's another floating note</note>
      <pb/>
      <divGen type="whatever"/>
      <div1>
        <head>notes here</head>
        <note/>
        <note/>
      </div1>
      <div1>
        <div2>
          <div3>
            <div4>
              <div5>
                <div6>
                  <div7/>
                </div6>
              </div5>
            </div4>
          </div3>
        </div2>
      </div1>
      <closer>And so to bed</closer>
      <pb/>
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
@@ -1,1 +1,72 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE TEI SYSTEM "testfand.dtd" []>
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
+      <pb />
+      <opener>hello<lb /> world</opener>
+      <pb />
+      <head>Let's not get too far a head</head>
+      <lb />
+      <divGen type='foo' />
+      <pb />
+      <p>Hello world</p>
+      <note n='1' />
+      <div1>
+        <note n='2' />
+        <head>Section heading</head>
+        <p xml:id='p1'>the words<note n='2'>This note contains a <lb />
+	whatever that means</note>
+</p>
+        <note n='3' />
+        <p xml:lang='is' xml:id='p2'>the words</p>
+        <div2>
+          <head>subsection heading</head>
+          <p>hello</p>
+          <pb n='10' />
+          <pb n='211' />
+          <p />
+        </div2>
+      </div1>
+      <pb />
+      <note n='4'>And here's another floating note</note>
+      <pb />
+      <divGen type='whatever' />
+      <div1>
+        <head>notes here</head>
+        <note />
+        <note />
+      </div1>
+      <div1>
+        <div2>
+          <div3>
+            <div4>
+              <div5>
+                <div6>
+                  <div7 />
+                </div6>
+              </div5>
+            </div4>
+          </div3>
+        </div2>
+      </div1>
+      <closer>And so to bed</closer>
+      <pb />
+    </body>
+  </text>
+</TEI>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE TEI SYSTEM "testfand.dtd" []>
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
      <pb />
      <opener>hello<lb /> world</opener>
      <pb />
      <head>Let's not get too far a head</head>
      <lb />
      <divGen type='foo' />
      <pb />
      <p>Hello world</p>
      <note n='1' />
      <div1>
        <note n='2' />
        <head>Section heading</head>
        <p xml:id='p1'>the words<note n='2'>This note contains a <lb />
	whatever that means</note>
</p>
        <note n='3' />
        <p xml:lang='is' xml:id='p2'>the words</p>
        <div2>
          <head>subsection heading</head>
          <p>hello</p>
          <pb n='10' />
          <pb n='211' />
          <p />
        </div2>
      </div1>
      <pb />
      <note n='4'>And here's another floating note</note>
      <pb />
      <divGen type='whatever' />
      <div1>
        <head>notes here</head>
        <note />
        <note />
      </div1>
      <div1>
        <div2>
          <div3>
            <div4>
              <div5>
                <div6>
                  <div7 />
                </div6>
              </div5>
            </div4>
          </div3>
        </div2>
      </div1>
      <closer>And so to bed</closer>
      <pb />
    </body>
  </text>
</TEI>

`````

### Expected (prettier)

`````xml
ERROR
`````
