# externals/plugin-astro/basic/html-style-attribute/input.astro

## Option 1

`````json
{"printWidth":80,"astro":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,1 @@
-<div style="color:red;;background:blue">x</div>
+<div style="color: red; background: blue">x</div>

`````

### Actual (oxfmt)

`````astro
<div style="color: red; background: blue">x</div>

`````

### Expected (prettier)

`````astro
<div style="color:red;;background:blue">x</div>

`````
