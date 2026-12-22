# externals/plugin-svelte/scripts-styles-empty-handling.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,7 +1,5 @@
 <script module></script>
 
-<script>
-</script>
+<script></script>
 
-<style>
-</style>
+<style></style>

`````

### Actual (oxfmt)

`````svelte
<script module></script>

<script></script>

<style></style>

`````

### Expected (prettier)

`````svelte
<script module></script>

<script>
</script>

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
@@ -1,7 +1,5 @@
 <script module></script>
 
-<script>
-</script>
+<script></script>
 
-<style>
-</style>
+<style></style>

`````

### Actual (oxfmt)

`````svelte
<script module></script>

<script></script>

<style></style>

`````

### Expected (prettier)

`````svelte
<script module></script>

<script>
</script>

<style>
</style>

`````
