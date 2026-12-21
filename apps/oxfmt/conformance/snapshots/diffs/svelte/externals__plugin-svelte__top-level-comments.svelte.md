# externals/plugin-svelte/top-level-comments.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,13 +1,11 @@
 <!-- svelte options -->
 <svelte:options />
 
 <!-- code goes here -->
-<script>
-</script>
+<script></script>
 
 <!-- here's the actual HTML -->
 <h1>Title</h1>
 
 <!-- add your styles here -->
-<style>
-</style>
+<style></style>

`````

### Actual (oxfmt)

`````svelte
<!-- svelte options -->
<svelte:options />

<!-- code goes here -->
<script></script>

<!-- here's the actual HTML -->
<h1>Title</h1>

<!-- add your styles here -->
<style></style>

`````

### Expected (prettier)

`````svelte
<!-- svelte options -->
<svelte:options />

<!-- code goes here -->
<script>
</script>

<!-- here's the actual HTML -->
<h1>Title</h1>

<!-- add your styles here -->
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
@@ -1,13 +1,11 @@
 <!-- svelte options -->
 <svelte:options />
 
 <!-- code goes here -->
-<script>
-</script>
+<script></script>
 
 <!-- add your styles here -->
-<style>
-</style>
+<style></style>
 
 <!-- here's the actual HTML -->
 <h1>Title</h1>

`````

### Actual (oxfmt)

`````svelte
<!-- svelte options -->
<svelte:options />

<!-- code goes here -->
<script></script>

<!-- add your styles here -->
<style></style>

<!-- here's the actual HTML -->
<h1>Title</h1>

`````

### Expected (prettier)

`````svelte
<!-- svelte options -->
<svelte:options />

<!-- code goes here -->
<script>
</script>

<!-- add your styles here -->
<style>
</style>

<!-- here's the actual HTML -->
<h1>Title</h1>

`````
