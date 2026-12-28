# externals/plugin-svelte/preserve-whitespace-keep-hugging.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,6 +1,7 @@
 <svelte:options preserveWhitespace />
 
 <span title="long-attribute">hello</span>
-<span title="long-attribute">left<b title="long-attribute">middle</b>right</span
+<span title="long-attribute"
+  >left<b title="long-attribute">middle</b>right</span
 >
 <Component title="long-attribute">hello</Component>

`````

### Actual (oxfmt)

`````svelte
<svelte:options preserveWhitespace />

<span title="long-attribute">hello</span>
<span title="long-attribute"
  >left<b title="long-attribute">middle</b>right</span
>
<Component title="long-attribute">hello</Component>

`````

### Expected (prettier)

`````svelte
<svelte:options preserveWhitespace />

<span title="long-attribute">hello</span>
<span title="long-attribute">left<b title="long-attribute">middle</b>right</span
>
<Component title="long-attribute">hello</Component>

`````
