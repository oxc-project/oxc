# externals/plugin-astro/other/expression-in-inline-tag/input.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,5 +1,14 @@
-<span class="class"
-  >{['long', 'long', 'long', 'long', 'long', 'long', 'long', 'long', 'long', 'long', 'long', 'expression'].join(
-    '',
-  )}</span
->
+<span class="class">{[
+  'long',
+  'long',
+  'long',
+  'long',
+  'long',
+  'long',
+  'long',
+  'long',
+  'long',
+  'long',
+  'long',
+  'expression',
+].join('')}</span>

`````

### Actual (oxfmt)

`````astro
<span class="class">{[
  'long',
  'long',
  'long',
  'long',
  'long',
  'long',
  'long',
  'long',
  'long',
  'long',
  'long',
  'expression',
].join('')}</span>

`````

### Expected (prettier)

`````astro
<span class="class"
  >{['long', 'long', 'long', 'long', 'long', 'long', 'long', 'long', 'long', 'long', 'long', 'expression'].join(
    '',
  )}</span
>

`````
