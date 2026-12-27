# externals/plugin-astro/basic/html-class-attribute-with-line-breaks/input.astro

## Option 1

`````json
{"printWidth":80,"astro":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,5 +1,1 @@
-<div
-  class="sm:p-0 p-0
-		m-2 sm:m-1
-		border"
-></div>
+<div class="sm:p-0 p-0 m-2 sm:m-1 border"></div>

`````

### Actual (oxfmt)

`````astro
<div class="sm:p-0 p-0 m-2 sm:m-1 border"></div>

`````

### Expected (prettier)

`````astro
<div
  class="sm:p-0 p-0
		m-2 sm:m-1
		border"
></div>

`````

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,5 +1,1 @@
-<div
-  class="sm:p-0 p-0
-		m-2 sm:m-1
-		border"
-></div>
+<div class="sm:p-0 p-0 m-2 sm:m-1 border"></div>

`````

### Actual (oxfmt)

`````astro
<div class="sm:p-0 p-0 m-2 sm:m-1 border"></div>

`````

### Expected (prettier)

`````astro
<div
  class="sm:p-0 p-0
		m-2 sm:m-1
		border"
></div>

`````
