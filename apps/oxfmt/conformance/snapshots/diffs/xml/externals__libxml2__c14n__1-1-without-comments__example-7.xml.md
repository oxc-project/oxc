# externals/libxml2/c14n/1-1-without-comments/example-7.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,11 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE doc [
+<!ATTLIST e2 xml:space (default|preserve) 'preserve'>
+<!ATTLIST e3 id ID #IMPLIED>
+]>
+<doc xmlns="http://www.ietf.org" xmlns:w3c="http://www.w3.org">
+   <e1>
+      <e2 xmlns="">
+         <e3 id="E3" />
+      </e2>
+   </e1>
+</doc>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE doc [
<!ATTLIST e2 xml:space (default|preserve) 'preserve'>
<!ATTLIST e3 id ID #IMPLIED>
]>
<doc xmlns="http://www.ietf.org" xmlns:w3c="http://www.w3.org">
   <e1>
      <e2 xmlns="">
         <e3 id="E3" />
      </e2>
   </e1>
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
@@ -1,1 +1,13 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE doc [
+<!ATTLIST e2 xml:space (default|preserve) 'preserve'>
+<!ATTLIST e3 id ID #IMPLIED>
+]>
+<doc
+  xmlns="http://www.ietf.org"
+  xmlns:w3c="http://www.w3.org">
+  <e1>
+    <e2 xmlns="">
+      <e3 id="E3"/>
+    </e2>
+  </e1>
+</doc>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE doc [
<!ATTLIST e2 xml:space (default|preserve) 'preserve'>
<!ATTLIST e3 id ID #IMPLIED>
]>
<doc
  xmlns="http://www.ietf.org"
  xmlns:w3c="http://www.w3.org">
  <e1>
    <e2 xmlns="">
      <e3 id="E3"/>
    </e2>
  </e1>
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
@@ -1,1 +1,11 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE doc [
+<!ATTLIST e2 xml:space (default|preserve) 'preserve'>
+<!ATTLIST e3 id ID #IMPLIED>
+]>
+<doc xmlns='http://www.ietf.org' xmlns:w3c='http://www.w3.org'>
+  <e1>
+    <e2 xmlns=''>
+      <e3 id='E3' />
+    </e2>
+  </e1>
+</doc>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE doc [
<!ATTLIST e2 xml:space (default|preserve) 'preserve'>
<!ATTLIST e3 id ID #IMPLIED>
]>
<doc xmlns='http://www.ietf.org' xmlns:w3c='http://www.w3.org'>
  <e1>
    <e2 xmlns=''>
      <e3 id='E3' />
    </e2>
  </e1>
</doc>

`````

### Expected (prettier)

`````xml
ERROR
`````
