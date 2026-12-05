# externals/libxml2/valid/cond_sect1.xml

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
+<!DOCTYPE doc SYSTEM "dtds/cond_sect1.dtd" [
+    <!ENTITY % include "INCLUDE">
+    <!ENTITY % ignore  "IGNORE">
+]>
+<doc>
+    <child>text</child>
+</doc>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE doc SYSTEM "dtds/cond_sect1.dtd" [
    <!ENTITY % include "INCLUDE">
    <!ENTITY % ignore  "IGNORE">
]>
<doc>
    <child>text</child>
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
@@ -1,1 +1,7 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE doc SYSTEM "dtds/cond_sect1.dtd" [
+    <!ENTITY % include "INCLUDE">
+    <!ENTITY % ignore  "IGNORE">
+]>
+<doc>
+  <child>text</child>
+</doc>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE doc SYSTEM "dtds/cond_sect1.dtd" [
    <!ENTITY % include "INCLUDE">
    <!ENTITY % ignore  "IGNORE">
]>
<doc>
  <child>text</child>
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
@@ -1,1 +1,7 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE doc SYSTEM "dtds/cond_sect1.dtd" [
+    <!ENTITY % include "INCLUDE">
+    <!ENTITY % ignore  "IGNORE">
+]>
+<doc>
+  <child>text</child>
+</doc>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE doc SYSTEM "dtds/cond_sect1.dtd" [
    <!ENTITY % include "INCLUDE">
    <!ENTITY % ignore  "IGNORE">
]>
<doc>
  <child>text</child>
</doc>

`````

### Expected (prettier)

`````xml
ERROR
`````
