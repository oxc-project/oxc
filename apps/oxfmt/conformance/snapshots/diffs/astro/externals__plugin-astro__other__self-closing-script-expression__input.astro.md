# externals/plugin-astro/other/self-closing-script-expression/input.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -2,13 +2,11 @@
 const show = true
 ---
 
 <head>
-  {show && (
-    <script
-      is:inline
-      defer
-      src="https://example.com/script.js"
-      data-website-id="00000000-0000-0000-0000-000000000000"
-    />
-  )}
+  {show && <script
+    is:inline
+    defer
+    src="https://example.com/script.js"
+    data-website-id="00000000-0000-0000-0000-000000000000"
+  />}
 </head>

`````

### Actual (oxfmt)

`````astro
---
const show = true
---

<head>
  {show && <script
    is:inline
    defer
    src="https://example.com/script.js"
    data-website-id="00000000-0000-0000-0000-000000000000"
  />}
</head>

`````

### Expected (prettier)

`````astro
---
const show = true
---

<head>
  {show && (
    <script
      is:inline
      defer
      src="https://example.com/script.js"
      data-website-id="00000000-0000-0000-0000-000000000000"
    />
  )}
</head>

`````
