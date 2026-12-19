# externals/plugin-svelte/head-title-keep-hugging.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,1 +1,3 @@
-<svelte:head><title>TitleThatIsLongEnoughToForceWrapping</title></svelte:head>
+<svelte:head>
+  <title>TitleThatIsLongEnoughToForceWrapping</title>
+</svelte:head>

`````

### Actual (oxfmt)

`````svelte
<svelte:head>
  <title>TitleThatIsLongEnoughToForceWrapping</title>
</svelte:head>

`````

### Expected (prettier)

`````svelte
<svelte:head><title>TitleThatIsLongEnoughToForceWrapping</title></svelte:head>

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
@@ -1,1 +1,3 @@
-<svelte:head><title>TitleThatIsLongEnoughToForceWrapping</title></svelte:head>
+<svelte:head>
+  <title>TitleThatIsLongEnoughToForceWrapping</title>
+</svelte:head>

`````

### Actual (oxfmt)

`````svelte
<svelte:head>
  <title>TitleThatIsLongEnoughToForceWrapping</title>
</svelte:head>

`````

### Expected (prettier)

`````svelte
<svelte:head><title>TitleThatIsLongEnoughToForceWrapping</title></svelte:head>

`````
