# externals/tei/P5/Test/testtite1.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -20,9 +20,10 @@
   </teiHeader>
   <text>
     <body>
       <list>
-	<item> <tite:b>bold, with <foreign>qualcuno differente</foreign></tite:b></item>
+	<item> <tite:b>bold, with <foreign
+            >qualcuno differente</foreign></tite:b></item>
 	<item> <tite:i>italic, with <foreign
             >qualcuno differente</foreign></tite:i></item>
 	<item> <tite:smcap>small caps, with <foreign
             >qualcuno differente</foreign></tite:smcap></item>

`````

### Actual (oxfmt)

`````xml
<TEI
  xmlns="http://www.tei-c.org/ns/1.0"
  xmlns:tite="http://www.tei-c.org/ns/tite/1.0"
>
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
	<item> <tite:b>bold, with <foreign
            >qualcuno differente</foreign></tite:b></item>
	<item> <tite:i>italic, with <foreign
            >qualcuno differente</foreign></tite:i></item>
	<item> <tite:smcap>small caps, with <foreign
            >qualcuno differente</foreign></tite:smcap></item>
	<item> <tite:ul>small caps, with <foreign
            >qualcuno differente</foreign></tite:ul></item>
	<item> <tite:sup>superscript, with <foreign
            >qualcuno differente</foreign></tite:sup></item>
	<item> <tite:sub>subscript, with <foreign
            >qualcuno differente</foreign></tite:sub></item>
      </list>
    </body>
  </text>
</TEI>

`````

### Expected (prettier)

`````xml
<TEI
  xmlns="http://www.tei-c.org/ns/1.0"
  xmlns:tite="http://www.tei-c.org/ns/tite/1.0"
>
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
	<item> <tite:b>bold, with <foreign>qualcuno differente</foreign></tite:b></item>
	<item> <tite:i>italic, with <foreign
            >qualcuno differente</foreign></tite:i></item>
	<item> <tite:smcap>small caps, with <foreign
            >qualcuno differente</foreign></tite:smcap></item>
	<item> <tite:ul>small caps, with <foreign
            >qualcuno differente</foreign></tite:ul></item>
	<item> <tite:sup>superscript, with <foreign
            >qualcuno differente</foreign></tite:sup></item>
	<item> <tite:sub>subscript, with <foreign
            >qualcuno differente</foreign></tite:sub></item>
      </list>
    </body>
  </text>
</TEI>

`````
