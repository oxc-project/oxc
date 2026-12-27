# externals/plugin-svelte-printer/toplevel-blocks2.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,9 +1,7 @@
-<script>
-</script>
+<script></script>
 
 <Component>bla</Component>
 
 <span>bla</span>
 
-<style>
-</style>
+<style></style>

`````

### Actual (oxfmt)

`````svelte
<script></script>

<Component>bla</Component>

<span>bla</span>

<style></style>

`````

### Expected (prettier)

`````svelte
<script>
</script>

<Component>bla</Component>

<span>bla</span>

<style>
</style>

`````

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"htmlWhitespaceSensitivity":"ignore","bracketSameLine":true,"svelteIndentScriptAndStyle":true,"svelteSortOrder":"options-scripts-styles-markup","svelte":{"indentScriptAndStyle":true,"sortOrder":"options-scripts-styles-markup"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,9 +1,7 @@
-<script>
-</script>
+<script></script>
 
-<style>
-</style>
+<style></style>
 
 <Component>bla</Component>
 
 <span>bla</span>

`````

### Actual (oxfmt)

`````svelte
<script></script>

<style></style>

<Component>bla</Component>

<span>bla</span>

`````

### Expected (prettier)

`````svelte
<script>
</script>

<style>
</style>

<Component>bla</Component>

<span>bla</span>

`````
