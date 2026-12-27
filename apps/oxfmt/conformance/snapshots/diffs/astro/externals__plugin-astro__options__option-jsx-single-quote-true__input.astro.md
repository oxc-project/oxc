# externals/plugin-astro/options/option-jsx-single-quote-true/input.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -10,8 +10,10 @@
   {hello + 'hello'}
   {hello + 'hello'}
 </h1>
 <ul class="list">
-  {[1, 2, 3].map((value) => <li class="list-item">{'hello' + value}</li>)}
+  {[1, 2, 3].map((value) => (
+    <li class="list-item">{'hello' + value}</li>
+  ))}
 </ul>
 
 <div title="Jake's dog"></div>

`````

### Actual (oxfmt)

`````astro
---
const myVar = `lorem "quoted"`
const myVar2 = 'lorem'
function hello() {
  return 'hello' + 'lorem'
}
---

<h1 class="hello">
  {hello + 'hello'}
  {hello + 'hello'}
</h1>
<ul class="list">
  {[1, 2, 3].map((value) => (
    <li class="list-item">{'hello' + value}</li>
  ))}
</ul>

<div title="Jake's dog"></div>

`````

### Expected (prettier)

`````astro
---
const myVar = `lorem "quoted"`
const myVar2 = 'lorem'
function hello() {
  return 'hello' + 'lorem'
}
---

<h1 class="hello">
  {hello + 'hello'}
  {hello + 'hello'}
</h1>
<ul class="list">
  {[1, 2, 3].map((value) => <li class="list-item">{'hello' + value}</li>)}
</ul>

<div title="Jake's dog"></div>

`````
