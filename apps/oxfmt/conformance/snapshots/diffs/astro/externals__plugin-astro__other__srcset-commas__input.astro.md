# externals/plugin-astro/other/srcset-commas/input.astro

## Option 1

`````json
{"printWidth":80,"astro":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,4 +1,4 @@
 <img srcset="data:image/png;base64,AAAA 1x, b.png 2x" />
 <img srcset="a.png?x=1,2 1x" />
-<img srcset="a.png 1x,b.png 2x" />
+<img srcset="a.png 1x, b.png 2x" />
 <img srcset="a.png, b.png" />

`````

### Actual (oxfmt)

`````astro
<img srcset="data:image/png;base64,AAAA 1x, b.png 2x" />
<img srcset="a.png?x=1,2 1x" />
<img srcset="a.png 1x, b.png 2x" />
<img srcset="a.png, b.png" />

`````

### Expected (prettier)

`````astro
<img srcset="data:image/png;base64,AAAA 1x, b.png 2x" />
<img srcset="a.png?x=1,2 1x" />
<img srcset="a.png 1x,b.png 2x" />
<img srcset="a.png, b.png" />

`````
