# externals/plugin-svelte-printer/s-after-style-tag.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,4 +1,3 @@
 sssssweet
 
-<style>
-</style>
+<style></style>

`````

### Actual (oxfmt)

`````svelte
sssssweet

<style></style>

`````

### Expected (prettier)

`````svelte
sssssweet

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
@@ -1,4 +1,3 @@
-<style>
-</style>
+<style></style>
 
 sssssweet

`````

### Actual (oxfmt)

`````svelte
<style></style>

sssssweet

`````

### Expected (prettier)

`````svelte
<style>
</style>

sssssweet

`````
