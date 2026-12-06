# externals/libxml2/valid/pe-in-text-decl.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,4 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE doc SYSTEM "dtds/pe-in-text-decl.dtd" [
+  <!ENTITY % ent "foo">
+]>
+<doc />

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE doc SYSTEM "dtds/pe-in-text-decl.dtd" [
  <!ENTITY % ent "foo">
]>
<doc />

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
@@ -1,1 +1,4 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE doc SYSTEM "dtds/pe-in-text-decl.dtd" [
+  <!ENTITY % ent "foo">
+]>
+<doc/>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE doc SYSTEM "dtds/pe-in-text-decl.dtd" [
  <!ENTITY % ent "foo">
]>
<doc/>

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
@@ -1,1 +1,4 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE doc SYSTEM "dtds/pe-in-text-decl.dtd" [
+  <!ENTITY % ent "foo">
+]>
+<doc />

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE doc SYSTEM "dtds/pe-in-text-decl.dtd" [
  <!ENTITY % ent "foo">
]>
<doc />

`````

### Expected (prettier)

`````xml
ERROR
`````
