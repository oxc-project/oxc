# externals/libxml2/valid/UTF16Entity.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,7 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE foo [
+<!ELEMENT foo (root*)>
+<!ELEMENT root EMPTY>
+<!ENTITY utf16b SYSTEM "dtds/utf16b.ent">
+<!ENTITY utf16l SYSTEM "dtds/utf16l.ent">
+]>
+<foo> &utf16b; &utf16l; </foo>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE foo [
<!ELEMENT foo (root*)>
<!ELEMENT root EMPTY>
<!ENTITY utf16b SYSTEM "dtds/utf16b.ent">
<!ENTITY utf16l SYSTEM "dtds/utf16l.ent">
]>
<foo> &utf16b; &utf16l; </foo>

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
@@ -1,1 +1,9 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE foo [
+<!ELEMENT foo (root*)>
+<!ELEMENT root EMPTY>
+<!ENTITY utf16b SYSTEM "dtds/utf16b.ent">
+<!ENTITY utf16l SYSTEM "dtds/utf16l.ent">
+]>
+<foo>
+  &utf16b; &utf16l;
+</foo>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE foo [
<!ELEMENT foo (root*)>
<!ELEMENT root EMPTY>
<!ENTITY utf16b SYSTEM "dtds/utf16b.ent">
<!ENTITY utf16l SYSTEM "dtds/utf16l.ent">
]>
<foo>
  &utf16b; &utf16l;
</foo>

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
@@ -1,1 +1,9 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE foo [
+<!ELEMENT foo (root*)>
+<!ELEMENT root EMPTY>
+<!ENTITY utf16b SYSTEM "dtds/utf16b.ent">
+<!ENTITY utf16l SYSTEM "dtds/utf16l.ent">
+]>
+<foo>
+  &utf16b; &utf16l;
+</foo>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE foo [
<!ELEMENT foo (root*)>
<!ELEMENT root EMPTY>
<!ENTITY utf16b SYSTEM "dtds/utf16b.ent">
<!ENTITY utf16l SYSTEM "dtds/utf16l.ent">
]>
<foo>
  &utf16b; &utf16l;
</foo>

`````

### Expected (prettier)

`````xml
ERROR
`````
