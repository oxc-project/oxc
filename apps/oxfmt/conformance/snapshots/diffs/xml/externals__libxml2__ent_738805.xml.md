# externals/libxml2/ent_738805.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,15 @@
-ERROR
\ No newline at end of file
+<?xml version="1.0" encoding="ISO-8859-1" ?>
+<!DOCTYPE somedoc [
+  <!ENTITY a   "something">
+  <!ENTITY b   "&a;">
+]>
+<somedoc>
+
+<somebeacon someattribute="&b;" />
+
+&a; should appear after colon: &a;
+&b; should appear after colon: &a;
+&a; should appear after colon: &b;
+&b; should appear after colon: &b;
+
+</somedoc>

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" encoding="ISO-8859-1" ?>
<!DOCTYPE somedoc [
  <!ENTITY a   "something">
  <!ENTITY b   "&a;">
]>
<somedoc>

<somebeacon someattribute="&b;" />

&a; should appear after colon: &a;
&b; should appear after colon: &a;
&a; should appear after colon: &b;
&b; should appear after colon: &b;

</somedoc>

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
@@ -1,1 +1,21 @@
-ERROR
\ No newline at end of file
+<?xml version="1.0" encoding="ISO-8859-1"?>
+<!DOCTYPE somedoc [
+  <!ENTITY a   "something">
+  <!ENTITY b   "&a;">
+]>
+<somedoc>
+  <somebeacon someattribute="&b;"/>
+
+  &a;
+  should appear after colon:
+  &a;
+  &b;
+  should appear after colon:
+  &a;
+  &a;
+  should appear after colon:
+  &b;
+  &b;
+  should appear after colon:
+  &b;
+</somedoc>

`````

### Actual (oxfmt)

`````xml
<?xml version="1.0" encoding="ISO-8859-1"?>
<!DOCTYPE somedoc [
  <!ENTITY a   "something">
  <!ENTITY b   "&a;">
]>
<somedoc>
  <somebeacon someattribute="&b;"/>

  &a;
  should appear after colon:
  &a;
  &b;
  should appear after colon:
  &a;
  &a;
  should appear after colon:
  &b;
  &b;
  should appear after colon:
  &b;
</somedoc>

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
@@ -1,1 +1,15 @@
-ERROR
\ No newline at end of file
+<?xml version='1.0' encoding='ISO-8859-1' ?>
+<!DOCTYPE somedoc [
+  <!ENTITY a   "something">
+  <!ENTITY b   "&a;">
+]>
+<somedoc>
+
+<somebeacon someattribute='&b;' />
+
+&a; should appear after colon: &a;
+&b; should appear after colon: &a;
+&a; should appear after colon: &b;
+&b; should appear after colon: &b;
+
+</somedoc>

`````

### Actual (oxfmt)

`````xml
<?xml version='1.0' encoding='ISO-8859-1' ?>
<!DOCTYPE somedoc [
  <!ENTITY a   "something">
  <!ENTITY b   "&a;">
]>
<somedoc>

<somebeacon someattribute='&b;' />

&a; should appear after colon: &a;
&b; should appear after colon: &a;
&a; should appear after colon: &b;
&b; should appear after colon: &b;

</somedoc>

`````

### Expected (prettier)

`````xml
ERROR
`````
