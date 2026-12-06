# externals/libxml2/issue655.xml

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
+<!DOCTYPE test [
+  <!ENTITY newline "&#x26;#xA;">
+]>
+<test newline="&newline;" />

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE test [
  <!ENTITY newline "&#x26;#xA;">
]>
<test newline="&newline;" />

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
+<!DOCTYPE test [
+  <!ENTITY newline "&#x26;#xA;">
+]>
+<test newline="&newline;"/>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE test [
  <!ENTITY newline "&#x26;#xA;">
]>
<test newline="&newline;"/>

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
+<!DOCTYPE test [
+  <!ENTITY newline "&#x26;#xA;">
+]>
+<test newline='&newline;' />

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE test [
  <!ENTITY newline "&#x26;#xA;">
]>
<test newline='&newline;' />

`````

### Expected (prettier)

`````xml
ERROR
`````
