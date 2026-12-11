# externals/plugin-astro/other/dotted-component-name/input.astro

## Option 1

`````json
{"printWidth":80,"astro":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -16,10 +16,8 @@
 </Astro.self>
 <div>
   <Astro.self>text</Astro.self>
 </div>
-<Astro.self class="a-very-long-class-name-that-pushes-this-past-eighty-columns">
-  text
-</Astro.self>
+<Astro.self class="a-very-long-class-name-that-pushes-this-past-eighty-columns">text</Astro.self>
 <Astro.self class="a-very-long-class-name-that-pushes-this-past-eighty-cols">
   <img src="a.png" />
 </Astro.self>

`````

### Actual (oxfmt)

`````astro
<Astro.self>
  <slot />
</Astro.self>
<Astro.self>
  <p>x</p>
</Astro.self>
<Astro.self>text</Astro.self>
<Astro.self />
<Astro.self></Astro.self>
<Ns.Deep.Thing>
  <slot />
</Ns.Deep.Thing>
<Astro.self>
  <slot />
  <slot name="x" />
</Astro.self>
<div>
  <Astro.self>text</Astro.self>
</div>
<Astro.self class="a-very-long-class-name-that-pushes-this-past-eighty-columns">text</Astro.self>
<Astro.self class="a-very-long-class-name-that-pushes-this-past-eighty-cols">
  <img src="a.png" />
</Astro.self>

`````

### Expected (prettier)

`````astro
<Astro.self>
  <slot />
</Astro.self>
<Astro.self>
  <p>x</p>
</Astro.self>
<Astro.self>text</Astro.self>
<Astro.self />
<Astro.self></Astro.self>
<Ns.Deep.Thing>
  <slot />
</Ns.Deep.Thing>
<Astro.self>
  <slot />
  <slot name="x" />
</Astro.self>
<div>
  <Astro.self>text</Astro.self>
</div>
<Astro.self class="a-very-long-class-name-that-pushes-this-past-eighty-columns">
  text
</Astro.self>
<Astro.self class="a-very-long-class-name-that-pushes-this-past-eighty-cols">
  <img src="a.png" />
</Astro.self>

`````
