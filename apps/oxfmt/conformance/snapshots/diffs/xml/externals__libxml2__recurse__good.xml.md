# externals/libxml2/recurse/good.xml

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,100 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE foo [
+<!ENTITY f "some internal data">
+<!ENTITY e "&f;&f;">
+<!ENTITY d "&e;&e;">
+]>
+<foo>&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
+&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;</foo>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE foo [
<!ENTITY f "some internal data">
<!ENTITY e "&f;&f;">
<!ENTITY d "&e;&e;">
]>
<foo>&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;
&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;</foo>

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
+<!DOCTYPE foo [
+<!ENTITY f "some internal data">
+<!ENTITY e "&f;&f;">
+<!ENTITY d "&e;&e;">
+]>
+<foo>
+  &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d;
+</foo>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE foo [
<!ENTITY f "some internal data">
<!ENTITY e "&f;&f;">
<!ENTITY d "&e;&e;">
]>
<foo>
  &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d;
</foo>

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
+<!DOCTYPE foo [
+<!ENTITY f "some internal data">
+<!ENTITY e "&f;&f;">
+<!ENTITY d "&e;&e;">
+]>
+<foo>
+  &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d;
+</foo>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE foo [
<!ENTITY f "some internal data">
<!ENTITY e "&f;&f;">
<!ENTITY d "&e;&e;">
]>
<foo>
  &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d; &d;
</foo>

`````

### Expected (prettier)

`````xml
ERROR
`````
