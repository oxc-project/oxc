# externals/plugin-svelte-printer/inline-element-single-text.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,8 +1,8 @@
-<span> hi</span>
-<span>hi </span>
-<span> hi </span>
 <span>hi</span>
-<span> {hi}</span>
-<span>{hi} </span>
-<span> {hi} </span>
+<span>hi</span>
+<span>hi</span>
+<span>hi</span>
 <span>{hi}</span>
+<span>{hi}</span>
+<span>{hi}</span>
+<span>{hi}</span>

`````

### Actual (oxfmt)

`````svelte
<span>hi</span>
<span>hi</span>
<span>hi</span>
<span>hi</span>
<span>{hi}</span>
<span>{hi}</span>
<span>{hi}</span>
<span>{hi}</span>

`````

### Expected (prettier)

`````svelte
<span> hi</span>
<span>hi </span>
<span> hi </span>
<span>hi</span>
<span> {hi}</span>
<span>{hi} </span>
<span> {hi} </span>
<span>{hi}</span>

`````
