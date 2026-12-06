# externals/libxml2/defattr2.xml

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
+<!DOCTYPE doc [
+<!ELEMENT doc EMPTY>
+<!ATTLIST doc
+     defatt  (0|1)   "0"
+     xmlns:tst CDATA #FIXED "http://example.org"
+     tst:att (0|1)   "1">
+]>
+<doc att="1" />

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE doc [
<!ELEMENT doc EMPTY>
<!ATTLIST doc
     defatt  (0|1)   "0"
     xmlns:tst CDATA #FIXED "http://example.org"
     tst:att (0|1)   "1">
]>
<doc att="1" />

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
@@ -1,1 +1,8 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE doc [
+<!ELEMENT doc EMPTY>
+<!ATTLIST doc
+     defatt  (0|1)   "0"
+     xmlns:tst CDATA #FIXED "http://example.org"
+     tst:att (0|1)   "1">
+]>
+<doc att="1"/>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE doc [
<!ELEMENT doc EMPTY>
<!ATTLIST doc
     defatt  (0|1)   "0"
     xmlns:tst CDATA #FIXED "http://example.org"
     tst:att (0|1)   "1">
]>
<doc att="1"/>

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
+<!DOCTYPE doc [
+<!ELEMENT doc EMPTY>
+<!ATTLIST doc
+     defatt  (0|1)   "0"
+     xmlns:tst CDATA #FIXED "http://example.org"
+     tst:att (0|1)   "1">
+]>
+<doc att='1' />

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE doc [
<!ELEMENT doc EMPTY>
<!ATTLIST doc
     defatt  (0|1)   "0"
     xmlns:tst CDATA #FIXED "http://example.org"
     tst:att (0|1)   "1">
]>
<doc att='1' />

`````

### Expected (prettier)

`````xml
ERROR
`````
