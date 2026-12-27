# externals/plugin-astro/other/style-attribute-quotes/input.astro

## Option 1

`````json
{"printWidth":80,"astro":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,5 +1,5 @@
-<div style="font-family: 'Foo Bar'">x</div>
-<div style="background: url('a.png')">x</div>
-<div style='font-family: "Foo Bar"'>x</div>
-<div style="content: 'a'">x</div>
-<div style="font-family: 'Foo Bar', serif; color: red">x</div>
+<div style="font-family: &quot;Foo Bar&quot;">x</div>
+<div style="background: url(&quot;a.png&quot;)">x</div>
+<div style="font-family: &quot;Foo Bar&quot;">x</div>
+<div style="content: &quot;a&quot;">x</div>
+<div style="font-family: &quot;Foo Bar&quot;, serif; color: red">x</div>

`````

### Actual (oxfmt)

`````astro
<div style="font-family: &quot;Foo Bar&quot;">x</div>
<div style="background: url(&quot;a.png&quot;)">x</div>
<div style="font-family: &quot;Foo Bar&quot;">x</div>
<div style="content: &quot;a&quot;">x</div>
<div style="font-family: &quot;Foo Bar&quot;, serif; color: red">x</div>

`````

### Expected (prettier)

`````astro
<div style="font-family: 'Foo Bar'">x</div>
<div style="background: url('a.png')">x</div>
<div style='font-family: "Foo Bar"'>x</div>
<div style="content: 'a'">x</div>
<div style="font-family: 'Foo Bar', serif; color: red">x</div>

`````
