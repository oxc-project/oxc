# externals/plugin-astro/other/doctype-with-extra-attributes/input.astro

## Option 1

`````json
{"printWidth":80,"astro":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -5,9 +5,9 @@
 
 const colors = ["red", "yellow", "blue"];
 ---
 
-<!doctype html PUBLIC "-//W3C//DTD HTML 4.01 Transitional//EN" "http://www.w3.org/TR/html4/loose.dtd">
+<!DOCTYPE html PUBLIC "-//W3C//DTD HTML 4.01 Transitional//EN" "http://www.w3.org/TR/html4/loose.dtd">
 <html lang="en">
   <head>
     <title>My site</title>
   </head>

`````

### Actual (oxfmt)

`````astro
---
import Color from "../components/Color.jsx";

let title = "My Site";

const colors = ["red", "yellow", "blue"];
---

<!DOCTYPE html PUBLIC "-//W3C//DTD HTML 4.01 Transitional//EN" "http://www.w3.org/TR/html4/loose.dtd">
<html lang="en">
  <head>
    <title>My site</title>
  </head>
  <body>
    <h1>{title}</h1>

    {
      "I'm some super long text and oh boy I sure do hope this formatter doesn't break me!"
    }

    {colors.map((color) => (
      <div>
        <Color name={color} />
      </div>
    ))}
  </body>
</html>

`````

### Expected (prettier)

`````astro
---
import Color from "../components/Color.jsx";

let title = "My Site";

const colors = ["red", "yellow", "blue"];
---

<!doctype html PUBLIC "-//W3C//DTD HTML 4.01 Transitional//EN" "http://www.w3.org/TR/html4/loose.dtd">
<html lang="en">
  <head>
    <title>My site</title>
  </head>
  <body>
    <h1>{title}</h1>

    {
      "I'm some super long text and oh boy I sure do hope this formatter doesn't break me!"
    }

    {colors.map((color) => (
      <div>
        <Color name={color} />
      </div>
    ))}
  </body>
</html>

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
@@ -5,9 +5,9 @@
 
 const colors = ['red', 'yellow', 'blue']
 ---
 
-<!doctype html PUBLIC "-//W3C//DTD HTML 4.01 Transitional//EN" "http://www.w3.org/TR/html4/loose.dtd">
+<!DOCTYPE html PUBLIC "-//W3C//DTD HTML 4.01 Transitional//EN" "http://www.w3.org/TR/html4/loose.dtd">
 <html lang="en">
   <head>
     <title>My site</title>
   </head>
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

<!DOCTYPE html PUBLIC "-//W3C//DTD HTML 4.01 Transitional//EN" "http://www.w3.org/TR/html4/loose.dtd">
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

<!doctype html PUBLIC "-//W3C//DTD HTML 4.01 Transitional//EN" "http://www.w3.org/TR/html4/loose.dtd">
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
