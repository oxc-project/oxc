# externals/libxml2/c14n/1-1-without-comments/example-4.xml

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
+<!DOCTYPE doc [<!ATTLIST normId id ID #IMPLIED>]>
+<doc>
+   <text>First line&#x0d;&#10;Second line</text>
+   <value>&#x32;</value>
+   <compute><![CDATA[value>"0" && value<"10" ?"valid":"error"]]></compute>
+   <compute
+    expr='value>"0" &amp;&amp; value&lt;"10" ?"valid":"error"'
+  >valid</compute>
+   <norm attr=' &apos;   &#x20;&#13;&#xa;&#9;   &apos; ' />
+   <normId id=' &apos;   &#x20;&#13;&#xa;&#9;   &apos; ' />
+</doc>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE doc [<!ATTLIST normId id ID #IMPLIED>]>
<doc>
   <text>First line&#x0d;&#10;Second line</text>
   <value>&#x32;</value>
   <compute><![CDATA[value>"0" && value<"10" ?"valid":"error"]]></compute>
   <compute
    expr='value>"0" &amp;&amp; value&lt;"10" ?"valid":"error"'
  >valid</compute>
   <norm attr=' &apos;   &#x20;&#13;&#xa;&#9;   &apos; ' />
   <normId id=' &apos;   &#x20;&#13;&#xa;&#9;   &apos; ' />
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
@@ -1,1 +1,16 @@
-ERROR
\ No newline at end of file
+<!DOCTYPE doc [<!ATTLIST normId id ID #IMPLIED>]>
+<doc>
+  <text>
+    First line &#x0d; &#10; Second line
+  </text>
+  <value>
+    &#x32;
+  </value>
+  <compute><![CDATA[value>"0" && value<"10" ?"valid":"error"]]></compute>
+  <compute
+    expr="value>&quot;0&quot; &amp;&amp; value&lt;&quot;10&quot; ?&quot;valid&quot;:&quot;error&quot;">
+    valid
+  </compute>
+  <norm attr=" &apos;   &#x20;&#13;&#xa;&#9;   &apos; "/>
+  <normId id=" &apos;   &#x20;&#13;&#xa;&#9;   &apos; "/>
+</doc>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE doc [<!ATTLIST normId id ID #IMPLIED>]>
<doc>
  <text>
    First line &#x0d; &#10; Second line
  </text>
  <value>
    &#x32;
  </value>
  <compute><![CDATA[value>"0" && value<"10" ?"valid":"error"]]></compute>
  <compute
    expr="value>&quot;0&quot; &amp;&amp; value&lt;&quot;10&quot; ?&quot;valid&quot;:&quot;error&quot;">
    valid
  </compute>
  <norm attr=" &apos;   &#x20;&#13;&#xa;&#9;   &apos; "/>
  <normId id=" &apos;   &#x20;&#13;&#xa;&#9;   &apos; "/>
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
+<!DOCTYPE doc [<!ATTLIST normId id ID #IMPLIED>]>
+<doc>
+  <text>First line&#x0d;&#10;Second line</text>
+  <value>
+    &#x32;
+  </value>
+  <compute><![CDATA[value>"0" && value<"10" ?"valid":"error"]]></compute>
+  <compute expr='value>"0" &amp;&amp; value&lt;"10" ?"valid":"error"'>valid</compute>
+  <norm attr=' &apos;   &#x20;&#13;&#xa;&#9;   &apos; ' />
+  <normId id=' &apos;   &#x20;&#13;&#xa;&#9;   &apos; ' />
+</doc>

`````

### Actual (oxfmt)

`````xml
<!DOCTYPE doc [<!ATTLIST normId id ID #IMPLIED>]>
<doc>
  <text>First line&#x0d;&#10;Second line</text>
  <value>
    &#x32;
  </value>
  <compute><![CDATA[value>"0" && value<"10" ?"valid":"error"]]></compute>
  <compute expr='value>"0" &amp;&amp; value&lt;"10" ?"valid":"error"'>valid</compute>
  <norm attr=' &apos;   &#x20;&#13;&#xa;&#9;   &apos; ' />
  <normId id=' &apos;   &#x20;&#13;&#xa;&#9;   &apos; ' />
</doc>

`````

### Expected (prettier)

`````xml
ERROR
`````
