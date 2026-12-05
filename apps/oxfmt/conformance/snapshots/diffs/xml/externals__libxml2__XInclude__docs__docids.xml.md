# externals/libxml2/XInclude/docs/docids.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,17 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE book [
+<!ELEMENT book (doc*)>
+<!ELEMENT doc (isid*)>
+<!ELEMENT isid EMPTY>
+<!ATTLIST isid myid ID #IMPLIED>
+]>
+<book>
+<doc>
+<isid myid="mine" />
+<isid myid="dup" />
+</doc>
+<!-- including another XML document with IDs -->
+<xinclude:include
+    xmlns:xinclude="http://www.w3.org/2001/XInclude"
+    href="../ents/ids.xml"
+  />
+</book>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE book [
<!ELEMENT book (doc*)>
<!ELEMENT doc (isid*)>
<!ELEMENT isid EMPTY>
<!ATTLIST isid myid ID #IMPLIED>
]>
<book>
<doc>
<isid myid="mine" />
<isid myid="dup" />
</doc>
<!-- including another XML document with IDs -->
<xinclude:include
    xmlns:xinclude="http://www.w3.org/2001/XInclude"
    href="../ents/ids.xml"
  />
</book>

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
@@ -1,1 +1,16 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE book [
+<!ELEMENT book (doc*)>
+<!ELEMENT doc (isid*)>
+<!ELEMENT isid EMPTY>
+<!ATTLIST isid myid ID #IMPLIED>
+]>
+<book>
+  <doc>
+    <isid myid="mine"/>
+    <isid myid="dup"/>
+  </doc>
+  <!-- including another XML document with IDs -->
+  <xinclude:include
+    xmlns:xinclude="http://www.w3.org/2001/XInclude"
+    href="../ents/ids.xml"/>
+</book>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE book [
<!ELEMENT book (doc*)>
<!ELEMENT doc (isid*)>
<!ELEMENT isid EMPTY>
<!ATTLIST isid myid ID #IMPLIED>
]>
<book>
  <doc>
    <isid myid="mine"/>
    <isid myid="dup"/>
  </doc>
  <!-- including another XML document with IDs -->
  <xinclude:include
    xmlns:xinclude="http://www.w3.org/2001/XInclude"
    href="../ents/ids.xml"/>
</book>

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
@@ -1,1 +1,14 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE book [
+<!ELEMENT book (doc*)>
+<!ELEMENT doc (isid*)>
+<!ELEMENT isid EMPTY>
+<!ATTLIST isid myid ID #IMPLIED>
+]>
+<book>
+  <doc>
+    <isid myid='mine' />
+    <isid myid='dup' />
+  </doc>
+  <!-- including another XML document with IDs -->
+  <xinclude:include xmlns:xinclude='http://www.w3.org/2001/XInclude' href='../ents/ids.xml' />
+</book>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE book [
<!ELEMENT book (doc*)>
<!ELEMENT doc (isid*)>
<!ELEMENT isid EMPTY>
<!ATTLIST isid myid ID #IMPLIED>
]>
<book>
  <doc>
    <isid myid='mine' />
    <isid myid='dup' />
  </doc>
  <!-- including another XML document with IDs -->
  <xinclude:include xmlns:xinclude='http://www.w3.org/2001/XInclude' href='../ents/ids.xml' />
</book>

`````

### Expected (prettier)

`````xml
ERROR
`````
