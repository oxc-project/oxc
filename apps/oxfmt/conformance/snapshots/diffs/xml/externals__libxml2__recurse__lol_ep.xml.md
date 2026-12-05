# externals/libxml2/recurse/lol_ep.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,10 @@
-ERROR
\ No newline at end of file
+<?xml version="1.0" ?>
+<!DOCTYPE billion [
+  <!ELEMENT billion (#PCDATA)>
+  <!ENTITY % p0 SYSTEM "p0.ent">
+  <!ENTITY % p1 SYSTEM "p1.ent">
+  <!ENTITY % p2 SYSTEM "p2.ent">
+  <!ENTITY % p3 SYSTEM "p3.ent">
+  %p3;
+]>
+<billion />

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" ?>
<!DOCTYPE billion [
  <!ELEMENT billion (#PCDATA)>
  <!ENTITY % p0 SYSTEM "p0.ent">
  <!ENTITY % p1 SYSTEM "p1.ent">
  <!ENTITY % p2 SYSTEM "p2.ent">
  <!ENTITY % p3 SYSTEM "p3.ent">
  %p3;
]>
<billion />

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
@@ -1,1 +1,10 @@
-ERROR
\ No newline at end of file
+<?xml version="1.0"?>
+<!DOCTYPE billion [
+  <!ELEMENT billion (#PCDATA)>
+  <!ENTITY % p0 SYSTEM "p0.ent">
+  <!ENTITY % p1 SYSTEM "p1.ent">
+  <!ENTITY % p2 SYSTEM "p2.ent">
+  <!ENTITY % p3 SYSTEM "p3.ent">
+  %p3;
+]>
+<billion/>

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0"?>
<!DOCTYPE billion [
  <!ELEMENT billion (#PCDATA)>
  <!ENTITY % p0 SYSTEM "p0.ent">
  <!ENTITY % p1 SYSTEM "p1.ent">
  <!ENTITY % p2 SYSTEM "p2.ent">
  <!ENTITY % p3 SYSTEM "p3.ent">
  %p3;
]>
<billion/>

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
@@ -1,1 +1,10 @@
-ERROR
\ No newline at end of file
+<?xml version='1.0' ?>
+<!DOCTYPE billion [
+  <!ELEMENT billion (#PCDATA)>
+  <!ENTITY % p0 SYSTEM "p0.ent">
+  <!ENTITY % p1 SYSTEM "p1.ent">
+  <!ENTITY % p2 SYSTEM "p2.ent">
+  <!ENTITY % p3 SYSTEM "p3.ent">
+  %p3;
+]>
+<billion />

`````

### Actual (oxfmt)

`````xml
<?xml version='1.0' ?>
<!DOCTYPE billion [
  <!ELEMENT billion (#PCDATA)>
  <!ENTITY % p0 SYSTEM "p0.ent">
  <!ENTITY % p1 SYSTEM "p1.ent">
  <!ENTITY % p2 SYSTEM "p2.ent">
  <!ENTITY % p3 SYSTEM "p3.ent">
  %p3;
]>
<billion />

`````

### Expected (prettier)

`````xml
ERROR
`````
