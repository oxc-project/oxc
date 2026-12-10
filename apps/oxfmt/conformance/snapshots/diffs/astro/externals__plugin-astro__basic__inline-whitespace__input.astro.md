# externals/plugin-astro/basic/inline-whitespace/input.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,7 +1,8 @@
 <a href="/"
   >Lorem ipsum, dolor sit amet consectetur adipisicing elit. Eum culpa quaerat hic voluptas veniam magni sed vero
   explicabo iste soluta labore totam dicta animi dolore.</a
 >
-<a href="/">Lorem ipsum, dolor sit amet consectetur adipisicing elit. Eum culpa quaerat hic voluptas veniam magni sed
-  vero explicabo iste soluta labore totam dicta animi dolore.
+<a href="/"
+  >Lorem ipsum, dolor sit amet consectetur adipisicing elit. Eum culpa quaerat hic voluptas veniam magni sed vero
+  explicabo iste soluta labore totam dicta animi dolore.
 </a>

`````

### Actual (oxfmt)

`````astro
<a href="/"
  >Lorem ipsum, dolor sit amet consectetur adipisicing elit. Eum culpa quaerat hic voluptas veniam magni sed vero
  explicabo iste soluta labore totam dicta animi dolore.</a
>
<a href="/"
  >Lorem ipsum, dolor sit amet consectetur adipisicing elit. Eum culpa quaerat hic voluptas veniam magni sed vero
  explicabo iste soluta labore totam dicta animi dolore.
</a>

`````

### Expected (prettier)

`````astro
<a href="/"
  >Lorem ipsum, dolor sit amet consectetur adipisicing elit. Eum culpa quaerat hic voluptas veniam magni sed vero
  explicabo iste soluta labore totam dicta animi dolore.</a
>
<a href="/">Lorem ipsum, dolor sit amet consectetur adipisicing elit. Eum culpa quaerat hic voluptas veniam magni sed
  vero explicabo iste soluta labore totam dicta animi dolore.
</a>

`````
