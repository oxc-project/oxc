# externals/plugin-svelte-printer/prettier-ignore-style.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,6 +1,5 @@
-<script>
-</script>
+<script></script>
 
 <h1>Title</h1>
 
 <!-- prettier-ignore -->

`````

### Actual (oxfmt)

`````svelte
<script></script>

<h1>Title</h1>

<!-- prettier-ignore -->
<style>
  .doNotFormatMe
{
}
</style>

`````

### Expected (prettier)

`````svelte
<script>
</script>

<h1>Title</h1>

<!-- prettier-ignore -->
<style>
  .doNotFormatMe
{
}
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
@@ -1,6 +1,5 @@
-<script>
-</script>
+<script></script>
 
 <!-- prettier-ignore -->
 <style>
   .doNotFormatMe

`````

### Actual (oxfmt)

`````svelte
<script></script>

<!-- prettier-ignore -->
<style>
  .doNotFormatMe
{
}
</style>

<h1>Title</h1>

`````

### Expected (prettier)

`````svelte
<script>
</script>

<!-- prettier-ignore -->
<style>
  .doNotFormatMe
{
}
</style>

<h1>Title</h1>

`````
