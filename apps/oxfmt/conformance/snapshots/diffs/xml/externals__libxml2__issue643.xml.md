# externals/libxml2/issue643.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,8 @@
-ERROR
\ No newline at end of file
+<?xml version="1.0" ?>
+<!DOCTYPE doc [
+    <!ATTLIST elem xmlns CDATA #FIXED 'urn:def2'>
+    <!ATTLIST elem xmlns:a CDATA #FIXED 'urn:a2'>
+]>
+<doc xmlns="urn:def" xmlns:a="urn:a">
+    <elem />
+</doc>

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" ?>
<!DOCTYPE doc [
    <!ATTLIST elem xmlns CDATA #FIXED 'urn:def2'>
    <!ATTLIST elem xmlns:a CDATA #FIXED 'urn:a2'>
]>
<doc xmlns="urn:def" xmlns:a="urn:a">
    <elem />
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
@@ -1,1 +1,10 @@
-ERROR
\ No newline at end of file
+<?xml version="1.0"?>
+<!DOCTYPE doc [
+    <!ATTLIST elem xmlns CDATA #FIXED 'urn:def2'>
+    <!ATTLIST elem xmlns:a CDATA #FIXED 'urn:a2'>
+]>
+<doc
+  xmlns="urn:def"
+  xmlns:a="urn:a">
+  <elem/>
+</doc>

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0"?>
<!DOCTYPE doc [
    <!ATTLIST elem xmlns CDATA #FIXED 'urn:def2'>
    <!ATTLIST elem xmlns:a CDATA #FIXED 'urn:a2'>
]>
<doc
  xmlns="urn:def"
  xmlns:a="urn:a">
  <elem/>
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
@@ -1,1 +1,8 @@
-ERROR
\ No newline at end of file
+<?xml version='1.0' ?>
+<!DOCTYPE doc [
+    <!ATTLIST elem xmlns CDATA #FIXED 'urn:def2'>
+    <!ATTLIST elem xmlns:a CDATA #FIXED 'urn:a2'>
+]>
+<doc xmlns='urn:def' xmlns:a='urn:a'>
+  <elem />
+</doc>

`````

### Actual (oxfmt)

`````xml
<?xml version='1.0' ?>
<!DOCTYPE doc [
    <!ATTLIST elem xmlns CDATA #FIXED 'urn:def2'>
    <!ATTLIST elem xmlns:a CDATA #FIXED 'urn:a2'>
]>
<doc xmlns='urn:def' xmlns:a='urn:a'>
  <elem />
</doc>

`````

### Expected (prettier)

`````xml
ERROR
`````
