# externals/libxml2/c14n/exc-without-comments/test-1.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,23 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE doc [<!ATTLIST e9 attr CDATA "default">]>
+<doc xmlns:foo="http://www.bar.org" xml:base="http://www.example.org/2002/">
+   <e1 />
+   <e2 />
+   <e3 name="elem3" id="elem3" />
+   <e4 name="elem4" id="elem4" />
+   <e5
+    a:attr="out"
+    b:attr="sorted"
+    attr2="all"
+    attr="I'm"
+    xmlns:b="http://www.ietf.org"
+    xmlns:a="http://www.w3.org"
+    xmlns="http://example.org"
+  />
+   <e6 xmlns="" test="../baz" xmlns:a="http://www.w3.org">
+       <e7 xmlns="http://www.ietf.org">
+           <e8 xmlns="" xmlns:a="http://www.w3.org" a:foo="bar">
+               <e9 xmlns="" xmlns:a="http://www.ietf.org" />
+           </e8>
+       </e7>
+   </e6>
+</doc>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE doc [<!ATTLIST e9 attr CDATA "default">]>
<doc xmlns:foo="http://www.bar.org" xml:base="http://www.example.org/2002/">
   <e1 />
   <e2 />
   <e3 name="elem3" id="elem3" />
   <e4 name="elem4" id="elem4" />
   <e5
    a:attr="out"
    b:attr="sorted"
    attr2="all"
    attr="I'm"
    xmlns:b="http://www.ietf.org"
    xmlns:a="http://www.w3.org"
    xmlns="http://example.org"
  />
   <e6 xmlns="" test="../baz" xmlns:a="http://www.w3.org">
       <e7 xmlns="http://www.ietf.org">
           <e8 xmlns="" xmlns:a="http://www.w3.org" a:foo="bar">
               <e9 xmlns="" xmlns:a="http://www.ietf.org" />
           </e8>
       </e7>
   </e6>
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
@@ -1,1 +1,36 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE doc [<!ATTLIST e9 attr CDATA "default">]>
+<doc
+  xmlns:foo="http://www.bar.org"
+  xml:base="http://www.example.org/2002/">
+  <e1/>
+  <e2/>
+  <e3
+    id="elem3"
+    name="elem3"/>
+  <e4
+    id="elem4"
+    name="elem4"/>
+  <e5
+    xmlns="http://example.org"
+    xmlns:a="http://www.w3.org"
+    xmlns:b="http://www.ietf.org"
+    a:attr="out"
+    b:attr="sorted"
+    attr="I'm"
+    attr2="all"/>
+  <e6
+    xmlns=""
+    xmlns:a="http://www.w3.org"
+    test="../baz">
+    <e7 xmlns="http://www.ietf.org">
+      <e8
+        xmlns=""
+        xmlns:a="http://www.w3.org"
+        a:foo="bar">
+        <e9
+          xmlns=""
+          xmlns:a="http://www.ietf.org"/>
+      </e8>
+    </e7>
+  </e6>
+</doc>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE doc [<!ATTLIST e9 attr CDATA "default">]>
<doc
  xmlns:foo="http://www.bar.org"
  xml:base="http://www.example.org/2002/">
  <e1/>
  <e2/>
  <e3
    id="elem3"
    name="elem3"/>
  <e4
    id="elem4"
    name="elem4"/>
  <e5
    xmlns="http://example.org"
    xmlns:a="http://www.w3.org"
    xmlns:b="http://www.ietf.org"
    a:attr="out"
    b:attr="sorted"
    attr="I'm"
    attr2="all"/>
  <e6
    xmlns=""
    xmlns:a="http://www.w3.org"
    test="../baz">
    <e7 xmlns="http://www.ietf.org">
      <e8
        xmlns=""
        xmlns:a="http://www.w3.org"
        a:foo="bar">
        <e9
          xmlns=""
          xmlns:a="http://www.ietf.org"/>
      </e8>
    </e7>
  </e6>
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
@@ -1,1 +1,23 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE doc [<!ATTLIST e9 attr CDATA "default">]>
+<doc xmlns:foo='http://www.bar.org' xml:base='http://www.example.org/2002/'>
+  <e1 />
+  <e2 />
+  <e3 name='elem3' id='elem3' />
+  <e4 name='elem4' id='elem4' />
+  <e5
+    a:attr='out'
+    b:attr='sorted'
+    attr2='all'
+    attr='I&apos;m'
+    xmlns:b='http://www.ietf.org'
+    xmlns:a='http://www.w3.org'
+    xmlns='http://example.org'
+  />
+  <e6 xmlns='' test='../baz' xmlns:a='http://www.w3.org'>
+    <e7 xmlns='http://www.ietf.org'>
+      <e8 xmlns='' xmlns:a='http://www.w3.org' a:foo='bar'>
+        <e9 xmlns='' xmlns:a='http://www.ietf.org' />
+      </e8>
+    </e7>
+  </e6>
+</doc>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE doc [<!ATTLIST e9 attr CDATA "default">]>
<doc xmlns:foo='http://www.bar.org' xml:base='http://www.example.org/2002/'>
  <e1 />
  <e2 />
  <e3 name='elem3' id='elem3' />
  <e4 name='elem4' id='elem4' />
  <e5
    a:attr='out'
    b:attr='sorted'
    attr2='all'
    attr='I&apos;m'
    xmlns:b='http://www.ietf.org'
    xmlns:a='http://www.w3.org'
    xmlns='http://example.org'
  />
  <e6 xmlns='' test='../baz' xmlns:a='http://www.w3.org'>
    <e7 xmlns='http://www.ietf.org'>
      <e8 xmlns='' xmlns:a='http://www.w3.org' a:foo='bar'>
        <e9 xmlns='' xmlns:a='http://www.ietf.org' />
      </e8>
    </e7>
  </e6>
</doc>

`````

### Expected (prettier)

`````xml
ERROR
`````
