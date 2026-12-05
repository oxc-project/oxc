# externals/libxml2/VCM/v15.xml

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
+<!DOCTYPE doc [
+<!ELEMENT doc ((a | b | c)*) >
+<!ELEMENT a EMPTY>
+<!ELEMENT b EMPTY>
+<!ELEMENT c EMPTY>
+]>
+<doc>
+<b />
+</doc>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE doc [
<!ELEMENT doc ((a | b | c)*) >
<!ELEMENT a EMPTY>
<!ELEMENT b EMPTY>
<!ELEMENT c EMPTY>
]>
<doc>
<b />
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
@@ -1,1 +1,9 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE doc [
+<!ELEMENT doc ((a | b | c)*) >
+<!ELEMENT a EMPTY>
+<!ELEMENT b EMPTY>
+<!ELEMENT c EMPTY>
+]>
+<doc>
+  <b/>
+</doc>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE doc [
<!ELEMENT doc ((a | b | c)*) >
<!ELEMENT a EMPTY>
<!ELEMENT b EMPTY>
<!ELEMENT c EMPTY>
]>
<doc>
  <b/>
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
@@ -1,1 +1,9 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE doc [
+<!ELEMENT doc ((a | b | c)*) >
+<!ELEMENT a EMPTY>
+<!ELEMENT b EMPTY>
+<!ELEMENT c EMPTY>
+]>
+<doc>
+  <b />
+</doc>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE doc [
<!ELEMENT doc ((a | b | c)*) >
<!ELEMENT a EMPTY>
<!ELEMENT b EMPTY>
<!ELEMENT c EMPTY>
]>
<doc>
  <b />
</doc>

`````

### Expected (prettier)

`````xml
ERROR
`````
