# externals/plugin-astro/other/shorthand-in-expression/input.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -2,11 +2,9 @@
 
 {enabled && <Header {hello} {content} />}
 
 {[].map((item) => {
-  return (
-    <>
-      <Header {hello} {content} />
-      <Header {content} />
-    </>
-  )
+  return <>
+    <Header {hello} {content} />
+    <Header {content} />
+  </>
 })}

`````

### Actual (oxfmt)

`````astro
{enabled && <Header {content} />}

{enabled && <Header {hello} {content} />}

{[].map((item) => {
  return <>
    <Header {hello} {content} />
    <Header {content} />
  </>
})}

`````

### Expected (prettier)

`````astro
{enabled && <Header {content} />}

{enabled && <Header {hello} {content} />}

{[].map((item) => {
  return (
    <>
      <Header {hello} {content} />
      <Header {content} />
    </>
  )
})}

`````
