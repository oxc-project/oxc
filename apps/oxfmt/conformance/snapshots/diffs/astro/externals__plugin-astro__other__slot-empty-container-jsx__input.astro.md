# externals/plugin-astro/other/slot-empty-container-jsx/input.astro

## Option 1

`````json
{"printWidth":80,"astro":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,17 +1,15 @@
 <div class="aside__content">
-  {" "}
-  <slot />{" "}
+  <slot />
 </div>
 <div class="aside__content">
   <slot />
 </div>
 <div class="aside__content">
   <slot />
 </div>
 <p>
-  {" "}
-  <slot />{" "}
+  <slot />
 </p>
 <div class="aside__content">
   <slot>fallback</slot>
 </div>

`````

### Actual (oxfmt)

`````astro
<div class="aside__content">
  <slot />
</div>
<div class="aside__content">
  <slot />
</div>
<div class="aside__content">
  <slot />
</div>
<p>
  <slot />
</p>
<div class="aside__content">
  <slot>fallback</slot>
</div>

`````

### Expected (prettier)

`````astro
<div class="aside__content">
  {" "}
  <slot />{" "}
</div>
<div class="aside__content">
  <slot />
</div>
<div class="aside__content">
  <slot />
</div>
<p>
  {" "}
  <slot />{" "}
</p>
<div class="aside__content">
  <slot>fallback</slot>
</div>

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
@@ -1,7 +1,7 @@
-<div class="aside__content"> <slot /> </div>
 <div class="aside__content"><slot /></div>
+<div class="aside__content"><slot /></div>
 <div class="aside__content">
   <slot />
 </div>
-<p> <slot /> </p>
+<p><slot /></p>
 <div class="aside__content"><slot>fallback</slot></div>

`````

### Actual (oxfmt)

`````astro
<div class="aside__content"><slot /></div>
<div class="aside__content"><slot /></div>
<div class="aside__content">
  <slot />
</div>
<p><slot /></p>
<div class="aside__content"><slot>fallback</slot></div>

`````

### Expected (prettier)

`````astro
<div class="aside__content"> <slot /> </div>
<div class="aside__content"><slot /></div>
<div class="aside__content">
  <slot />
</div>
<p> <slot /> </p>
<div class="aside__content"><slot>fallback</slot></div>

`````
