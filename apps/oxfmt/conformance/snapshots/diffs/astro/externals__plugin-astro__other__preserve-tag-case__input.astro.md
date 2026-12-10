# externals/plugin-astro/other/preserve-tag-case/input.astro

## Option 1

`````json
{"printWidth":80,"astro":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -5,6 +5,6 @@
 
 <div>
   <Footer>this is a footer component</Footer>
   <footer>this is a regular footer element</footer>
-  <Body />
+  <Body></Body>
 </div>

`````

### Actual (oxfmt)

`````astro
---
import Footer from "./Footer.astro";
import { Body } from "lib";
---

<div>
  <Footer>this is a footer component</Footer>
  <footer>this is a regular footer element</footer>
  <Body></Body>
</div>

`````

### Expected (prettier)

`````astro
---
import Footer from "./Footer.astro";
import { Body } from "lib";
---

<div>
  <Footer>this is a footer component</Footer>
  <footer>this is a regular footer element</footer>
  <Body />
</div>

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
@@ -5,6 +5,6 @@
 
 <div>
   <Footer>this is a footer component</Footer>
   <footer>this is a regular footer element</footer>
-  <Body />
+  <Body></Body>
 </div>

`````

### Actual (oxfmt)

`````astro
---
import Footer from './Footer.astro'
import { Body } from 'lib'
---

<div>
  <Footer>this is a footer component</Footer>
  <footer>this is a regular footer element</footer>
  <Body></Body>
</div>

`````

### Expected (prettier)

`````astro
---
import Footer from './Footer.astro'
import { Body } from 'lib'
---

<div>
  <Footer>this is a footer component</Footer>
  <footer>this is a regular footer element</footer>
  <Body />
</div>

`````
