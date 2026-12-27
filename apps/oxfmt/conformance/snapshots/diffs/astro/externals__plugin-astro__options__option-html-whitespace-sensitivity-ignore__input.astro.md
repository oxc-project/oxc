# externals/plugin-astro/options/option-html-whitespace-sensitivity-ignore/input.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,10 +1,12 @@
-<span class="dolorum atque aspernatur 1">Est molestiae sunt facilis quiasa architecto incidunt sint. Lorem ipsum, dolor
-  sit amet consectetur adipisicing elit. Odio, sint?
+<span class="dolorum atque aspernatur 1"
+  >Est molestiae sunt facilis quiasa architecto incidunt sint. Lorem ipsum, dolor sit amet consectetur adipisicing elit.
+  Odio, sint?
 </span>
 <span class="dolorum atque aspernatur 2">
   Est molestiae sunt facilis quiasa architecto incidunt sint. Lorem ipsum, dolor sit amet consectetur adipisicing elit.
-  Odio, sint? sunt facilis quiasa architecto</span>
+  Odio, sint? sunt facilis quiasa architecto</span
+>
 <span class="dolorum atque aspernatur 3"
   >Est molestiae sunt facilis quiasa architecto incidunt sint. Lorem ipsum, dolor sit amet consectetur adipisicing elit.
   Odio, sint? sunt facilis quiasa architecto</span
 >

`````

### Actual (oxfmt)

`````astro
<span class="dolorum atque aspernatur 1"
  >Est molestiae sunt facilis quiasa architecto incidunt sint. Lorem ipsum, dolor sit amet consectetur adipisicing elit.
  Odio, sint?
</span>
<span class="dolorum atque aspernatur 2">
  Est molestiae sunt facilis quiasa architecto incidunt sint. Lorem ipsum, dolor sit amet consectetur adipisicing elit.
  Odio, sint? sunt facilis quiasa architecto</span
>
<span class="dolorum atque aspernatur 3"
  >Est molestiae sunt facilis quiasa architecto incidunt sint. Lorem ipsum, dolor sit amet consectetur adipisicing elit.
  Odio, sint? sunt facilis quiasa architecto</span
>
<span class="dolorum atque aspernatur 4">
  Est molestiae sunt facilis quiasa architecto incidunt sint. Lorem ipsum, dolor sit amet consectetur adipisicing elit.
  Odio, sint? sunt facilis quiasa architecto
</span>
<div class="voluptatem architecto at 1">Architecto rerum architecto incidunt sint.</div>
<div class="voluptatem architecto at 2">Architecto rerum architecto incidunt sint.</div>
<div class="voluptatem architecto at 3">Architecto rerum architecto incidunt sint.</div>
<div class="voluptatem architecto at 4">Architecto rerum architecto incidunt sint.</div>

`````

### Expected (prettier)

`````astro
<span class="dolorum atque aspernatur 1">Est molestiae sunt facilis quiasa architecto incidunt sint. Lorem ipsum, dolor
  sit amet consectetur adipisicing elit. Odio, sint?
</span>
<span class="dolorum atque aspernatur 2">
  Est molestiae sunt facilis quiasa architecto incidunt sint. Lorem ipsum, dolor sit amet consectetur adipisicing elit.
  Odio, sint? sunt facilis quiasa architecto</span>
<span class="dolorum atque aspernatur 3"
  >Est molestiae sunt facilis quiasa architecto incidunt sint. Lorem ipsum, dolor sit amet consectetur adipisicing elit.
  Odio, sint? sunt facilis quiasa architecto</span
>
<span class="dolorum atque aspernatur 4">
  Est molestiae sunt facilis quiasa architecto incidunt sint. Lorem ipsum, dolor sit amet consectetur adipisicing elit.
  Odio, sint? sunt facilis quiasa architecto
</span>
<div class="voluptatem architecto at 1">Architecto rerum architecto incidunt sint.</div>
<div class="voluptatem architecto at 2">Architecto rerum architecto incidunt sint.</div>
<div class="voluptatem architecto at 3">Architecto rerum architecto incidunt sint.</div>
<div class="voluptatem architecto at 4">Architecto rerum architecto incidunt sint.</div>

`````
