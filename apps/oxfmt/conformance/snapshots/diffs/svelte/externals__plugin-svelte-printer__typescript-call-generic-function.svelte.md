# externals/plugin-svelte-printer/typescript-call-generic-function.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,3 +1,3 @@
 <script lang="typescript">
-  get<number>();
+    get<number>();
 </script>

`````

### Actual (oxfmt)

`````svelte
<script lang="typescript">
    get<number>();
</script>

`````

### Expected (prettier)

`````svelte
<script lang="typescript">
  get<number>();
</script>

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
@@ -1,3 +1,3 @@
 <script lang="typescript">
-  get<number>();
+    get<number>();
 </script>

`````

### Actual (oxfmt)

`````svelte
<script lang="typescript">
    get<number>();
</script>

`````

### Expected (prettier)

`````svelte
<script lang="typescript">
  get<number>();
</script>

`````
