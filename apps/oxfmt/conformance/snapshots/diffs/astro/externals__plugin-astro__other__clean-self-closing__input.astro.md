# externals/plugin-astro/other/clean-self-closing/input.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,6 +1,8 @@
 <p>
-  <b>test test test</b><br /> test test test test test test test test test test test test test test<br /> test test test
-  test test test test test test test test test test test<br /> test test test test test test test test test test test
-  test test test test test test test test test test test test test test test test test<br /> test test test test test
-  test test test test test test test test test
+  <b>test test test</b><br />
+  test test test test test test test test test test test test test test<br />
+  test test test test test test test test test test test test test test<br />
+  test test test test test test test test test test test test test test test test test test test test test test test
+  test test test test test<br />
+  test test test test test test test test test test test test test test
 </p>

`````

### Actual (oxfmt)

`````astro
<p>
  <b>test test test</b><br />
  test test test test test test test test test test test test test test<br />
  test test test test test test test test test test test test test test<br />
  test test test test test test test test test test test test test test test test test test test test test test test
  test test test test test<br />
  test test test test test test test test test test test test test test
</p>

`````

### Expected (prettier)

`````astro
<p>
  <b>test test test</b><br /> test test test test test test test test test test test test test test<br /> test test test
  test test test test test test test test test test test<br /> test test test test test test test test test test test
  test test test test test test test test test test test test test test test test test<br /> test test test test test
  test test test test test test test test test
</p>

`````
