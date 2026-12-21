# externals/plugin-astro/other/typescript-expression/input.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,5 +1,7 @@
-{[].map((item: string) => <div>
-  {item}
-</div>)}
+{[].map((item: string) => (
+  <div>
+    {item}
+  </div>
+))}
 
 <div class={[].map((item: string) => item).join()}></div>

`````

### Actual (oxfmt)

`````astro
{[].map((item: string) => (
  <div>
    {item}
  </div>
))}

<div class={[].map((item: string) => item).join()}></div>

`````

### Expected (prettier)

`````astro
{[].map((item: string) => <div>
  {item}
</div>)}

<div class={[].map((item: string) => item).join()}></div>

`````
