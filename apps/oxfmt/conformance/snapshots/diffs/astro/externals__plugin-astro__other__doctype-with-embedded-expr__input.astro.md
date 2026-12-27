# externals/plugin-astro/other/doctype-with-embedded-expr/input.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -15,7 +15,9 @@
     <h1>{title}</h1>
 
     {"I'm some super long text and oh boy I sure do hope this formatter doesn't break me!"}
 
-    {colors.map((color) => <div><Color name={color} /></div>)}
+    {colors.map((color) => (
+      <div><Color name={color} /></div>
+    ))}
   </body>
 </html>

`````

### Actual (oxfmt)

`````astro
---
import Color from '../components/Color.jsx'

let title = 'My Site'

const colors = ['red', 'yellow', 'blue']
---

<!doctype html>
<html lang="en">
  <head>
    <title>My site</title>
  </head>
  <body>
    <h1>{title}</h1>

    {"I'm some super long text and oh boy I sure do hope this formatter doesn't break me!"}

    {colors.map((color) => (
      <div><Color name={color} /></div>
    ))}
  </body>
</html>

`````

### Expected (prettier)

`````astro
---
import Color from '../components/Color.jsx'

let title = 'My Site'

const colors = ['red', 'yellow', 'blue']
---

<!doctype html>
<html lang="en">
  <head>
    <title>My site</title>
  </head>
  <body>
    <h1>{title}</h1>

    {"I'm some super long text and oh boy I sure do hope this formatter doesn't break me!"}

    {colors.map((color) => <div><Color name={color} /></div>)}
  </body>
</html>

`````
