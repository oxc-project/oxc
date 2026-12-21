# externals/plugin-astro/other/binary-expression/input.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,3 @@
-<h1>{1 + 2}</h1>
+<h1>
+  {1 + 2}
+</h1>

`````

### Actual (oxfmt)

`````astro
<h1>
  {1 + 2}
</h1>

`````

### Expected (prettier)

`````astro
<h1>{1 + 2}</h1>

`````
