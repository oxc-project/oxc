# externals/plugin-astro/basic/html-srcset-attribute/input.astro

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
 <img
-  srcset="a.png 1x,b.png 2x"
+  srcset="a.png 1x, b.png 2x"
   sizes="(max-width: 600px) 480px,1200px"
   src="a.png"
 />

`````

### Actual (oxfmt)

`````astro
<img
  srcset="a.png 1x, b.png 2x"
  sizes="(max-width: 600px) 480px,1200px"
  src="a.png"
/>

`````

### Expected (prettier)

`````astro
<img
  srcset="a.png 1x,b.png 2x"
  sizes="(max-width: 600px) 480px,1200px"
  src="a.png"
/>

`````
