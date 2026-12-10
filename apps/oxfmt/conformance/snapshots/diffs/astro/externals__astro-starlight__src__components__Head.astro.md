# externals/astro-starlight/src/components/Head.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,7 +1,5 @@
 ---
 const { head } = Astro.locals.starlightRoute
 ---
 
-{head.map(({ tag: Tag, attrs, content }) => (
-  <Tag {...attrs} set:html={content} />
-))}
+{head.map(({ tag: Tag, attrs, content }) => <Tag {...attrs} set:html={content} />)}

`````

### Actual (oxfmt)

`````astro
---
const { head } = Astro.locals.starlightRoute
---

{head.map(({ tag: Tag, attrs, content }) => <Tag {...attrs} set:html={content} />)}

`````

### Expected (prettier)

`````astro
---
const { head } = Astro.locals.starlightRoute
---

{head.map(({ tag: Tag, attrs, content }) => (
  <Tag {...attrs} set:html={content} />
))}

`````
