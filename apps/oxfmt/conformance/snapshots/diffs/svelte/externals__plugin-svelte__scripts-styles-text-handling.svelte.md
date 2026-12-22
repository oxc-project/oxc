# externals/plugin-svelte/scripts-styles-text-handling.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,10 +1,8 @@
 <!-- above module script -->
 <script module></script>
 
-<script>
-</script>
+<script></script>
 
 hello
 
-<style>
-</style>
+<style></style>

`````

### Actual (oxfmt)

`````svelte
<!-- above module script -->
<script module></script>

<script></script>

hello

<style></style>

`````

### Expected (prettier)

`````svelte
<!-- above module script -->
<script module></script>

<script>
</script>

hello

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
@@ -1,10 +1,8 @@
 <!-- above module script -->
 <script module></script>
 
-<script>
-</script>
+<script></script>
 
-<style>
-</style>
+<style></style>
 
 hello

`````

### Actual (oxfmt)

`````svelte
<!-- above module script -->
<script module></script>

<script></script>

<style></style>

hello

`````

### Expected (prettier)

`````svelte
<!-- above module script -->
<script module></script>

<script>
</script>

<style>
</style>

hello

`````
