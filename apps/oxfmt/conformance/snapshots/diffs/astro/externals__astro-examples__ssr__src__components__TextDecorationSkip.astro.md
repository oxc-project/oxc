# externals/astro-examples/ssr/src/components/TextDecorationSkip.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -12,8 +12,10 @@
   span {
     text-decoration: underline;
   }
 </style>
-{words.map((word, i) => <Fragment>
-  <span>{word}</span>
-  {i !== last && <Fragment>&#32;</Fragment>}
-</Fragment>)}
+{words.map((word, i) => (
+  <Fragment>
+    <span>{word}</span>
+    {i !== last && <Fragment>&#32;</Fragment>}
+  </Fragment>
+))}

`````

### Actual (oxfmt)

`````astro
---
interface Props {
  text: string
}

const { text } = Astro.props
const words = text.split(' ')
const last = words.length - 1
---

<style>
  span {
    text-decoration: underline;
  }
</style>
{words.map((word, i) => (
  <Fragment>
    <span>{word}</span>
    {i !== last && <Fragment>&#32;</Fragment>}
  </Fragment>
))}

`````

### Expected (prettier)

`````astro
---
interface Props {
  text: string
}

const { text } = Astro.props
const words = text.split(' ')
const last = words.length - 1
---

<style>
  span {
    text-decoration: underline;
  }
</style>
{words.map((word, i) => <Fragment>
  <span>{word}</span>
  {i !== last && <Fragment>&#32;</Fragment>}
</Fragment>)}

`````
