# externals/plugin-astro/basic/html-custom-elements/input.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,1 @@
-<custom-element> </custom-element>
+<custom-element></custom-element>

`````

### Actual (oxfmt)

`````astro
<custom-element></custom-element>

`````

### Expected (prettier)

`````astro
<custom-element> </custom-element>

`````
