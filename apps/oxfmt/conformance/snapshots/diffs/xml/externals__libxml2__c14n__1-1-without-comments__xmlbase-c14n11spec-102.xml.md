# externals/libxml2/c14n/1-1-without-comments/xmlbase-c14n11spec-102.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,20 @@
-ERROR
\ No newline at end of file
+<!--
+http://www.w3.org/TR/xmldsig2ed-tests/#c14n11xmlbase-c14n11spec-102
+
+Check that correct xml:base fixup is performed.
+-->
+<!DOCTYPE doc [
+  <!ATTLIST e2 xml:space (default|preserve) 'preserve'>
+  <!ATTLIST e3 id ID #IMPLIED>
+]>
+<doc
+  xmlns="http://www.ietf.org"
+  xmlns:w3c="http://www.w3.org"
+  xml:base="http://www.example.com/something/else"
+>
+     <e1>
+        <e2 xmlns="" xml:id="abc" xml:base="../bar/">
+           <e3 id="E3" xml:base="foo" />
+        </e2>
+     </e1>
+</doc>

`````

### Actual (oxfmt)

`````xml
<!--
http://www.w3.org/TR/xmldsig2ed-tests/#c14n11xmlbase-c14n11spec-102

Check that correct xml:base fixup is performed.
-->
<!DOCTYPE doc [
  <!ATTLIST e2 xml:space (default|preserve) 'preserve'>
  <!ATTLIST e3 id ID #IMPLIED>
]>
<doc
  xmlns="http://www.ietf.org"
  xmlns:w3c="http://www.w3.org"
  xml:base="http://www.example.com/something/else"
>
     <e1>
        <e2 xmlns="" xml:id="abc" xml:base="../bar/">
           <e3 id="E3" xml:base="foo" />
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
@@ -1,1 +1,24 @@
-ERROR
\ No newline at end of file
+<!--
+http://www.w3.org/TR/xmldsig2ed-tests/#c14n11xmlbase-c14n11spec-102
+
+Check that correct xml:base fixup is performed.
+-->
+<!DOCTYPE doc [
+  <!ATTLIST e2 xml:space (default|preserve) 'preserve'>
+  <!ATTLIST e3 id ID #IMPLIED>
+]>
+<doc
+  xmlns="http://www.ietf.org"
+  xmlns:w3c="http://www.w3.org"
+  xml:base="http://www.example.com/something/else">
+  <e1>
+    <e2
+      xmlns=""
+      xml:base="../bar/"
+      xml:id="abc">
+      <e3
+        xml:base="foo"
+        id="E3"/>
+    </e2>
+  </e1>
+</doc>

`````

### Actual (oxfmt)

`````xml
<!--
http://www.w3.org/TR/xmldsig2ed-tests/#c14n11xmlbase-c14n11spec-102

Check that correct xml:base fixup is performed.
-->
<!DOCTYPE doc [
  <!ATTLIST e2 xml:space (default|preserve) 'preserve'>
  <!ATTLIST e3 id ID #IMPLIED>
]>
<doc
  xmlns="http://www.ietf.org"
  xmlns:w3c="http://www.w3.org"
  xml:base="http://www.example.com/something/else">
  <e1>
    <e2
      xmlns=""
      xml:base="../bar/"
      xml:id="abc">
      <e3
        xml:base="foo"
        id="E3"/>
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
@@ -1,1 +1,16 @@
-ERROR
\ No newline at end of file
+<!--
+http://www.w3.org/TR/xmldsig2ed-tests/#c14n11xmlbase-c14n11spec-102
+
+Check that correct xml:base fixup is performed.
+-->
+<!DOCTYPE doc [
+  <!ATTLIST e2 xml:space (default|preserve) 'preserve'>
+  <!ATTLIST e3 id ID #IMPLIED>
+]>
+<doc xmlns='http://www.ietf.org' xmlns:w3c='http://www.w3.org' xml:base='http://www.example.com/something/else'>
+  <e1>
+    <e2 xmlns='' xml:id='abc' xml:base='../bar/'>
+      <e3 id='E3' xml:base='foo' />
+    </e2>
+  </e1>
+</doc>

`````

### Actual (oxfmt)

`````xml
<!--
http://www.w3.org/TR/xmldsig2ed-tests/#c14n11xmlbase-c14n11spec-102

Check that correct xml:base fixup is performed.
-->
<!DOCTYPE doc [
  <!ATTLIST e2 xml:space (default|preserve) 'preserve'>
  <!ATTLIST e3 id ID #IMPLIED>
]>
<doc xmlns='http://www.ietf.org' xmlns:w3c='http://www.w3.org' xml:base='http://www.example.com/something/else'>
  <e1>
    <e2 xmlns='' xml:id='abc' xml:base='../bar/'>
      <e3 id='E3' xml:base='foo' />
    </e2>
  </e1>
</doc>

`````

### Expected (prettier)

`````xml
ERROR
`````
