# externals/libxml2/recurse/lol_eg.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,9 @@
-ERROR
\ No newline at end of file
+<?xml version="1.0" ?>
+<!DOCTYPE billion [
+  <!ELEMENT billion (#PCDATA)>
+  <!ENTITY g0 SYSTEM "g0.ent">
+  <!ENTITY g1 SYSTEM "g1.ent">
+  <!ENTITY g2 SYSTEM "g2.ent">
+  <!ENTITY g3 SYSTEM "g3.ent">
+]>
+<billion>&g3;</billion>

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" ?>
<!DOCTYPE billion [
  <!ELEMENT billion (#PCDATA)>
  <!ENTITY g0 SYSTEM "g0.ent">
  <!ENTITY g1 SYSTEM "g1.ent">
  <!ENTITY g2 SYSTEM "g2.ent">
  <!ENTITY g3 SYSTEM "g3.ent">
]>
<billion>&g3;</billion>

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
@@ -1,1 +1,11 @@
-ERROR
\ No newline at end of file
+<?xml version="1.0"?>
+<!DOCTYPE billion [
+  <!ELEMENT billion (#PCDATA)>
+  <!ENTITY g0 SYSTEM "g0.ent">
+  <!ENTITY g1 SYSTEM "g1.ent">
+  <!ENTITY g2 SYSTEM "g2.ent">
+  <!ENTITY g3 SYSTEM "g3.ent">
+]>
+<billion>
+  &g3;
+</billion>

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0"?>
<!DOCTYPE billion [
  <!ELEMENT billion (#PCDATA)>
  <!ENTITY g0 SYSTEM "g0.ent">
  <!ENTITY g1 SYSTEM "g1.ent">
  <!ENTITY g2 SYSTEM "g2.ent">
  <!ENTITY g3 SYSTEM "g3.ent">
]>
<billion>
  &g3;
</billion>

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
@@ -1,1 +1,11 @@
-ERROR
\ No newline at end of file
+<?xml version='1.0' ?>
+<!DOCTYPE billion [
+  <!ELEMENT billion (#PCDATA)>
+  <!ENTITY g0 SYSTEM "g0.ent">
+  <!ENTITY g1 SYSTEM "g1.ent">
+  <!ENTITY g2 SYSTEM "g2.ent">
+  <!ENTITY g3 SYSTEM "g3.ent">
+]>
+<billion>
+  &g3;
+</billion>

`````

### Actual (oxfmt)

`````xml
<?xml version='1.0' ?>
<!DOCTYPE billion [
  <!ELEMENT billion (#PCDATA)>
  <!ENTITY g0 SYSTEM "g0.ent">
  <!ENTITY g1 SYSTEM "g1.ent">
  <!ENTITY g2 SYSTEM "g2.ent">
  <!ENTITY g3 SYSTEM "g3.ent">
]>
<billion>
  &g3;
</billion>

`````

### Expected (prettier)

`````xml
ERROR
`````
