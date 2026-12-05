# externals/libxml2/c14n/1-1-without-comments/example-1.xml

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
+<?xml-stylesheet   href="doc.xsl"
+   type="text/xsl"   ?>
+<!DOCTYPE doc SYSTEM "doc.dtd">
+<doc>Hello, world!<!-- Comment 1 --></doc>
+<?pi-without-data     ?>
+<!-- Comment 2 -->
+<!-- Comment 3 -->

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" ?>
<?xml-stylesheet   href="doc.xsl"
   type="text/xsl"   ?>
<!DOCTYPE doc SYSTEM "doc.dtd">
<doc>Hello, world!<!-- Comment 1 --></doc>
<?pi-without-data     ?>
<!-- Comment 2 -->
<!-- Comment 3 -->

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
+<?xml-stylesheet   href="doc.xsl"
+   type="text/xsl"   ?>
+<!DOCTYPE doc SYSTEM "doc.dtd">
+<doc>
+  Hello, world!
+  <!-- Comment 1 -->
+</doc>
+<?pi-without-data     ?>
+<!-- Comment 2 -->
+<!-- Comment 3 -->

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0"?>
<?xml-stylesheet   href="doc.xsl"
   type="text/xsl"   ?>
<!DOCTYPE doc SYSTEM "doc.dtd">
<doc>
  Hello, world!
  <!-- Comment 1 -->
</doc>
<?pi-without-data     ?>
<!-- Comment 2 -->
<!-- Comment 3 -->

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
+<?xml-stylesheet   href="doc.xsl"
+   type="text/xsl"   ?>
+<!DOCTYPE doc SYSTEM "doc.dtd">
+<doc>Hello, world!<!-- Comment 1 --></doc>
+<?pi-without-data     ?>
+<!-- Comment 2 -->
+<!-- Comment 3 -->

`````

### Actual (oxfmt)

`````xml
<?xml version='1.0' ?>
<?xml-stylesheet   href="doc.xsl"
   type="text/xsl"   ?>
<!DOCTYPE doc SYSTEM "doc.dtd">
<doc>Hello, world!<!-- Comment 1 --></doc>
<?pi-without-data     ?>
<!-- Comment 2 -->
<!-- Comment 3 -->

`````

### Expected (prettier)

`````xml
ERROR
`````
