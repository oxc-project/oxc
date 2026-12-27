# externals/plugin-astro/other/directive/input.astro

## Option 1

`````json
{"printWidth":80,"astro":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,11 +1,11 @@
 ---
 const content = "lorem";
 ---
 
-<h1 set:html={content} />
+<h1 set:html={content}></h1>
 
-<Component set:html={content} />
+<Component set:html={content}></Component>
 
 <div set:html={content}>
   <p>Fallback markup</p>
   <span>is kept</span>

`````

### Actual (oxfmt)

`````astro
---
const content = "lorem";
---

<h1 set:html={content}></h1>

<Component set:html={content}></Component>

<div set:html={content}>
  <p>Fallback markup</p>
  <span>is kept</span>
</div>

<div set:text={content}>fallback text</div>

`````

### Expected (prettier)

`````astro
---
const content = "lorem";
---

<h1 set:html={content} />

<Component set:html={content} />

<div set:html={content}>
  <p>Fallback markup</p>
  <span>is kept</span>
</div>

<div set:text={content}>fallback text</div>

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
@@ -1,11 +1,11 @@
 ---
 const content = 'lorem'
 ---
 
-<h1 set:html={content} />
+<h1 set:html={content}></h1>
 
-<Component set:html={content} />
+<Component set:html={content}></Component>
 
 <div set:html={content}>
   <p>Fallback markup</p>
   <span>is kept</span>

`````

### Actual (oxfmt)

`````astro
---
const content = 'lorem'
---

<h1 set:html={content}></h1>

<Component set:html={content}></Component>

<div set:html={content}>
  <p>Fallback markup</p>
  <span>is kept</span>
</div>

<div set:text={content}>fallback text</div>

`````

### Expected (prettier)

`````astro
---
const content = 'lorem'
---

<h1 set:html={content} />

<Component set:html={content} />

<div set:html={content}>
  <p>Fallback markup</p>
  <span>is kept</span>
</div>

<div set:text={content}>fallback text</div>

`````
