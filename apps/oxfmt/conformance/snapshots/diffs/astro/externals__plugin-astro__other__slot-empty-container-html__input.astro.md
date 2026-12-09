# externals/plugin-astro/other/slot-empty-container-html/input.astro

## Option 1

`````json
{"printWidth":80,"astro":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -32,14 +32,12 @@
   class="aside__content-with-a-very-long-class-name-that-wrap"
 >  <slot />  </div>
 <pre class="aside__content-with-a-very-long-class-name-that-wraps-here"><slot /></pre>
 <div class="aside__content">
-  {" "}
-  <slot />{" "}
+  <slot />
 </div>
 <p>
-  {" "}
-  <slot />{" "}
+  <slot />
 </p>
 <div class="aside__content">
   <slot />
   <slot name="x" />

`````

### Actual (oxfmt)

`````astro
<div class="aside__content">
  <slot />
</div>
<div class="aside__content-with-a-very-long-class-name-that-wraps">
  <slot />
</div>
<div class="aside__content-with-a-very-long-class-name-that-wraps" id="body">
  <slot />
</div>
<div class="aside__content">
  <slot />
</div>
<div class="aside__content-with-a-very-long-class-name-that-wraps">
  <slot />
  <slot name="x" />
</div>
<ul class="aside__content-with-a-very-long-class-name-that-wraps-here">
  <slot />
</ul>
<div class="aside__content-with-a-very-long-class-name-that-wraps">
  <slot>fallback</slot>
</div>
<div class="aside__content-with-a-very-long-class-name-that-wraps">
  <span>x</span>
</div>
<div
  is:raw
  class="aside__content-with-a-very-long-class-name-that-wrap"
><slot /></div>
<div
  is:raw
  class="aside__content-with-a-very-long-class-name-that-wrap"
>  <slot />  </div>
<pre class="aside__content-with-a-very-long-class-name-that-wraps-here"><slot /></pre>
<div class="aside__content">
  <slot />
</div>
<p>
  <slot />
</p>
<div class="aside__content">
  <slot />
  <slot name="x" />
</div>
<span> </span>
<a> </a>
<custom-el> </custom-el>

`````

### Expected (prettier)

`````astro
<div class="aside__content">
  <slot />
</div>
<div class="aside__content-with-a-very-long-class-name-that-wraps">
  <slot />
</div>
<div class="aside__content-with-a-very-long-class-name-that-wraps" id="body">
  <slot />
</div>
<div class="aside__content">
  <slot />
</div>
<div class="aside__content-with-a-very-long-class-name-that-wraps">
  <slot />
  <slot name="x" />
</div>
<ul class="aside__content-with-a-very-long-class-name-that-wraps-here">
  <slot />
</ul>
<div class="aside__content-with-a-very-long-class-name-that-wraps">
  <slot>fallback</slot>
</div>
<div class="aside__content-with-a-very-long-class-name-that-wraps">
  <span>x</span>
</div>
<div
  is:raw
  class="aside__content-with-a-very-long-class-name-that-wrap"
><slot /></div>
<div
  is:raw
  class="aside__content-with-a-very-long-class-name-that-wrap"
>  <slot />  </div>
<pre class="aside__content-with-a-very-long-class-name-that-wraps-here"><slot /></pre>
<div class="aside__content">
  {" "}
  <slot />{" "}
</div>
<p>
  {" "}
  <slot />{" "}
</p>
<div class="aside__content">
  <slot />
  <slot name="x" />
</div>
<span> </span>
<a> </a>
<custom-el> </custom-el>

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
@@ -4,19 +4,21 @@
 <div class="aside__content">
   <slot />
 </div>
 <div class="aside__content-with-a-very-long-class-name-that-wraps"><slot /><slot name="x" /></div>
-<ul class="aside__content-with-a-very-long-class-name-that-wraps-here"><slot /></ul>
+<ul class="aside__content-with-a-very-long-class-name-that-wraps-here"
+  ><slot
+/></ul>
 <div class="aside__content-with-a-very-long-class-name-that-wraps"><slot>fallback</slot></div>
 <div class="aside__content-with-a-very-long-class-name-that-wraps"><span>x</span></div>
 <div is:raw class="aside__content-with-a-very-long-class-name-that-wrap"><slot /></div>
 <div is:raw class="aside__content-with-a-very-long-class-name-that-wrap">  <slot />  </div>
 <pre class="aside__content-with-a-very-long-class-name-that-wraps-here"><slot /></pre>
-<div class="aside__content"> <slot /> </div>
-<p> <slot /> </p>
+<div class="aside__content"><slot /></div>
+<p><slot /></p>
 <div class="aside__content">
   <slot />
   <slot name="x" />
 </div>
 <span></span>
 <a></a>
-<custom-el> </custom-el>
+<custom-el></custom-el>

`````

### Actual (oxfmt)

`````astro
<div class="aside__content"><slot /></div>
<div class="aside__content-with-a-very-long-class-name-that-wraps"><slot /></div>
<div class="aside__content-with-a-very-long-class-name-that-wraps" id="body"><slot /></div>
<div class="aside__content">
  <slot />
</div>
<div class="aside__content-with-a-very-long-class-name-that-wraps"><slot /><slot name="x" /></div>
<ul class="aside__content-with-a-very-long-class-name-that-wraps-here"
  ><slot
/></ul>
<div class="aside__content-with-a-very-long-class-name-that-wraps"><slot>fallback</slot></div>
<div class="aside__content-with-a-very-long-class-name-that-wraps"><span>x</span></div>
<div is:raw class="aside__content-with-a-very-long-class-name-that-wrap"><slot /></div>
<div is:raw class="aside__content-with-a-very-long-class-name-that-wrap">  <slot />  </div>
<pre class="aside__content-with-a-very-long-class-name-that-wraps-here"><slot /></pre>
<div class="aside__content"><slot /></div>
<p><slot /></p>
<div class="aside__content">
  <slot />
  <slot name="x" />
</div>
<span></span>
<a></a>
<custom-el></custom-el>

`````

### Expected (prettier)

`````astro
<div class="aside__content"><slot /></div>
<div class="aside__content-with-a-very-long-class-name-that-wraps"><slot /></div>
<div class="aside__content-with-a-very-long-class-name-that-wraps" id="body"><slot /></div>
<div class="aside__content">
  <slot />
</div>
<div class="aside__content-with-a-very-long-class-name-that-wraps"><slot /><slot name="x" /></div>
<ul class="aside__content-with-a-very-long-class-name-that-wraps-here"><slot /></ul>
<div class="aside__content-with-a-very-long-class-name-that-wraps"><slot>fallback</slot></div>
<div class="aside__content-with-a-very-long-class-name-that-wraps"><span>x</span></div>
<div is:raw class="aside__content-with-a-very-long-class-name-that-wrap"><slot /></div>
<div is:raw class="aside__content-with-a-very-long-class-name-that-wrap">  <slot />  </div>
<pre class="aside__content-with-a-very-long-class-name-that-wraps-here"><slot /></pre>
<div class="aside__content"> <slot /> </div>
<p> <slot /> </p>
<div class="aside__content">
  <slot />
  <slot name="x" />
</div>
<span></span>
<a></a>
<custom-el> </custom-el>

`````
