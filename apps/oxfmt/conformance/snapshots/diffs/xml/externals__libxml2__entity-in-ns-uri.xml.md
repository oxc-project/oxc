# externals/libxml2/entity-in-ns-uri.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,7 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE doc [
+  <!ENTITY e "-">
+]>
+<doc>
+    <e xmlns="foo:x&#38;x&amp;x&apos;x&e;x" />
+    <e xmlns:ns="foo:x&#38;x&amp;x&apos;x&e;x" />
+</doc>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE doc [
  <!ENTITY e "-">
]>
<doc>
    <e xmlns="foo:x&#38;x&amp;x&apos;x&e;x" />
    <e xmlns:ns="foo:x&#38;x&amp;x&apos;x&e;x" />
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
@@ -1,1 +1,7 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE doc [
+  <!ENTITY e "-">
+]>
+<doc>
+  <e xmlns="foo:x&#38;x&amp;x&apos;x&e;x"/>
+  <e xmlns:ns="foo:x&#38;x&amp;x&apos;x&e;x"/>
+</doc>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE doc [
  <!ENTITY e "-">
]>
<doc>
  <e xmlns="foo:x&#38;x&amp;x&apos;x&e;x"/>
  <e xmlns:ns="foo:x&#38;x&amp;x&apos;x&e;x"/>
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
@@ -1,1 +1,7 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE doc [
+  <!ENTITY e "-">
+]>
+<doc>
+  <e xmlns='foo:x&#38;x&amp;x&apos;x&e;x' />
+  <e xmlns:ns='foo:x&#38;x&amp;x&apos;x&e;x' />
+</doc>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE doc [
  <!ENTITY e "-">
]>
<doc>
  <e xmlns='foo:x&#38;x&amp;x&apos;x&e;x' />
  <e xmlns:ns='foo:x&#38;x&amp;x&apos;x&e;x' />
</doc>

`````

### Expected (prettier)

`````xml
ERROR
`````
