# externals/libxml2/issue626.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,20 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE doc [
+<!ATTLIST e a1 CDATA #IMPLIED>
+<!ATTLIST e a2 CDATA #IMPLIED>
+<!ATTLIST e a3 CDATA #IMPLIED>
+<!ATTLIST e a4 CDATA #IMPLIED>
+<!ATTLIST e a5 CDATA #IMPLIED>
+<!ATTLIST e a6 CDATA #IMPLIED>
+]>
+<doc>
+    <!-- This tests whether xmlCleanSpecialAttr works. The attribute values
+         must not be normalized. -->
+    <e
+    a1=" x  x "
+    a2=" x  x "
+    a3=" x  x "
+    a4=" x  x "
+    a5=" x  x "
+    a6=" x  x "
+  />
+</doc>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE doc [
<!ATTLIST e a1 CDATA #IMPLIED>
<!ATTLIST e a2 CDATA #IMPLIED>
<!ATTLIST e a3 CDATA #IMPLIED>
<!ATTLIST e a4 CDATA #IMPLIED>
<!ATTLIST e a5 CDATA #IMPLIED>
<!ATTLIST e a6 CDATA #IMPLIED>
]>
<doc>
    <!-- This tests whether xmlCleanSpecialAttr works. The attribute values
         must not be normalized. -->
    <e
    a1=" x  x "
    a2=" x  x "
    a3=" x  x "
    a4=" x  x "
    a5=" x  x "
    a6=" x  x "
  />
</doc>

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
@@ -1,1 +1,19 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE doc [
+<!ATTLIST e a1 CDATA #IMPLIED>
+<!ATTLIST e a2 CDATA #IMPLIED>
+<!ATTLIST e a3 CDATA #IMPLIED>
+<!ATTLIST e a4 CDATA #IMPLIED>
+<!ATTLIST e a5 CDATA #IMPLIED>
+<!ATTLIST e a6 CDATA #IMPLIED>
+]>
+<doc>
+  <!-- This tests whether xmlCleanSpecialAttr works. The attribute values
+         must not be normalized. -->
+  <e
+    a1=" x  x "
+    a2=" x  x "
+    a3=" x  x "
+    a4=" x  x "
+    a5=" x  x "
+    a6=" x  x "/>
+</doc>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE doc [
<!ATTLIST e a1 CDATA #IMPLIED>
<!ATTLIST e a2 CDATA #IMPLIED>
<!ATTLIST e a3 CDATA #IMPLIED>
<!ATTLIST e a4 CDATA #IMPLIED>
<!ATTLIST e a5 CDATA #IMPLIED>
<!ATTLIST e a6 CDATA #IMPLIED>
]>
<doc>
  <!-- This tests whether xmlCleanSpecialAttr works. The attribute values
         must not be normalized. -->
  <e
    a1=" x  x "
    a2=" x  x "
    a3=" x  x "
    a4=" x  x "
    a5=" x  x "
    a6=" x  x "/>
</doc>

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
@@ -1,1 +1,13 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE doc [
+<!ATTLIST e a1 CDATA #IMPLIED>
+<!ATTLIST e a2 CDATA #IMPLIED>
+<!ATTLIST e a3 CDATA #IMPLIED>
+<!ATTLIST e a4 CDATA #IMPLIED>
+<!ATTLIST e a5 CDATA #IMPLIED>
+<!ATTLIST e a6 CDATA #IMPLIED>
+]>
+<doc>
+  <!-- This tests whether xmlCleanSpecialAttr works. The attribute values
+         must not be normalized. -->
+  <e a1=' x  x ' a2=' x  x ' a3=' x  x ' a4=' x  x ' a5=' x  x ' a6=' x  x ' />
+</doc>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE doc [
<!ATTLIST e a1 CDATA #IMPLIED>
<!ATTLIST e a2 CDATA #IMPLIED>
<!ATTLIST e a3 CDATA #IMPLIED>
<!ATTLIST e a4 CDATA #IMPLIED>
<!ATTLIST e a5 CDATA #IMPLIED>
<!ATTLIST e a6 CDATA #IMPLIED>
]>
<doc>
  <!-- This tests whether xmlCleanSpecialAttr works. The attribute values
         must not be normalized. -->
  <e a1=' x  x ' a2=' x  x ' a3=' x  x ' a4=' x  x ' a5=' x  x ' a6=' x  x ' />
</doc>

`````

### Expected (prettier)

`````xml
ERROR
`````
