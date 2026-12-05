# externals/libxml2/VCM/AttributeNmtokens.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,14 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE doc [
+	<!ELEMENT doc (norm+)>
+	<!ELEMENT norm EMPTY>
+	<!ATTLIST norm attr NMTOKENS #IMPLIED>
+]>
+<doc>
+	<norm attr=' foo bar
+' />
+	<norm attr='foobar
+
+' />
+	<norm attr='foo	 	bar	' />
+	<norm attr=' foo &#x20;bar' />
+</doc>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE doc [
	<!ELEMENT doc (norm+)>
	<!ELEMENT norm EMPTY>
	<!ATTLIST norm attr NMTOKENS #IMPLIED>
]>
<doc>
	<norm attr=' foo bar
' />
	<norm attr='foobar

' />
	<norm attr='foo	 	bar	' />
	<norm attr=' foo &#x20;bar' />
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
@@ -1,1 +1,14 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE doc [
+	<!ELEMENT doc (norm+)>
+	<!ELEMENT norm EMPTY>
+	<!ATTLIST norm attr NMTOKENS #IMPLIED>
+]>
+<doc>
+  <norm attr=" foo bar
+"/>
+  <norm attr="foobar
+
+"/>
+  <norm attr="foo	 	bar	"/>
+  <norm attr=" foo &#x20;bar"/>
+</doc>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE doc [
	<!ELEMENT doc (norm+)>
	<!ELEMENT norm EMPTY>
	<!ATTLIST norm attr NMTOKENS #IMPLIED>
]>
<doc>
  <norm attr=" foo bar
"/>
  <norm attr="foobar

"/>
  <norm attr="foo	 	bar	"/>
  <norm attr=" foo &#x20;bar"/>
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
@@ -1,1 +1,14 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE doc [
+	<!ELEMENT doc (norm+)>
+	<!ELEMENT norm EMPTY>
+	<!ATTLIST norm attr NMTOKENS #IMPLIED>
+]>
+<doc>
+  <norm attr=' foo bar
+' />
+  <norm attr='foobar
+
+' />
+  <norm attr='foo	 	bar	' />
+  <norm attr=' foo &#x20;bar' />
+</doc>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE doc [
	<!ELEMENT doc (norm+)>
	<!ELEMENT norm EMPTY>
	<!ATTLIST norm attr NMTOKENS #IMPLIED>
]>
<doc>
  <norm attr=' foo bar
' />
  <norm attr='foobar

' />
  <norm attr='foo	 	bar	' />
  <norm attr=' foo &#x20;bar' />
</doc>

`````

### Expected (prettier)

`````xml
ERROR
`````
