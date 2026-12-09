# externals/plugin-astro/other/slots/input.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,4 +1,4 @@
 <div>
-  <slot name="name1"> </slot>
+  <slot name="name1"></slot>
   <slot name="name2" />
 </div>

`````

### Actual (oxfmt)

`````astro
<div>
  <slot name="name1"></slot>
  <slot name="name2" />
</div>

`````

### Expected (prettier)

`````astro
<div>
  <slot name="name1"> </slot>
  <slot name="name2" />
</div>

`````
