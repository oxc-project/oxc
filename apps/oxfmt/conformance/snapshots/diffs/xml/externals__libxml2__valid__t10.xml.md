# externals/libxml2/valid/t10.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,12 @@
-ERROR
\ No newline at end of file
+<?xml version="1.0" standalone="yes" ?>
+<!DOCTYPE root [
+<!ELEMENT root  (cont1, (cont1, cont2?)+)>
+  <!ELEMENT cont1  EMPTY>
+  <!ELEMENT cont2  EMPTY>
+]>
+<root>
+  <cont1 />
+  <cont1 />
+  <cont1 />
+  <cont1 />
+</root>

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" standalone="yes" ?>
<!DOCTYPE root [
<!ELEMENT root  (cont1, (cont1, cont2?)+)>
  <!ELEMENT cont1  EMPTY>
  <!ELEMENT cont2  EMPTY>
]>
<root>
  <cont1 />
  <cont1 />
  <cont1 />
  <cont1 />
</root>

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
@@ -1,1 +1,12 @@
-ERROR
\ No newline at end of file
+<?xml version="1.0" standalone="yes"?>
+<!DOCTYPE root [
+<!ELEMENT root  (cont1, (cont1, cont2?)+)>
+  <!ELEMENT cont1  EMPTY>
+  <!ELEMENT cont2  EMPTY>
+]>
+<root>
+  <cont1/>
+  <cont1/>
+  <cont1/>
+  <cont1/>
+</root>

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" standalone="yes"?>
<!DOCTYPE root [
<!ELEMENT root  (cont1, (cont1, cont2?)+)>
  <!ELEMENT cont1  EMPTY>
  <!ELEMENT cont2  EMPTY>
]>
<root>
  <cont1/>
  <cont1/>
  <cont1/>
  <cont1/>
</root>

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
@@ -1,1 +1,12 @@
-ERROR
\ No newline at end of file
+<?xml version='1.0' standalone='yes' ?>
+<!DOCTYPE root [
+<!ELEMENT root  (cont1, (cont1, cont2?)+)>
+  <!ELEMENT cont1  EMPTY>
+  <!ELEMENT cont2  EMPTY>
+]>
+<root>
+  <cont1 />
+  <cont1 />
+  <cont1 />
+  <cont1 />
+</root>

`````

### Actual (oxfmt)

`````xml
<?xml version='1.0' standalone='yes' ?>
<!DOCTYPE root [
<!ELEMENT root  (cont1, (cont1, cont2?)+)>
  <!ELEMENT cont1  EMPTY>
  <!ELEMENT cont2  EMPTY>
]>
<root>
  <cont1 />
  <cont1 />
  <cont1 />
  <cont1 />
</root>

`````

### Expected (prettier)

`````xml
ERROR
`````
