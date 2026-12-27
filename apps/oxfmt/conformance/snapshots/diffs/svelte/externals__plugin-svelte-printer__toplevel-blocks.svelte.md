# externals/plugin-svelte-printer/toplevel-blocks.svelte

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
-<script>
-</script>
+<script></script>
 
 <Header />
 <main>
   <Router />
 </main>
 
-<style>
-</style>
+<style></style>

`````

### Actual (oxfmt)

`````svelte
<script></script>

<Header />
<main>
  <Router />
</main>

<style></style>

`````

### Expected (prettier)

`````svelte
<script>
</script>

<Header />
<main>
  <Router />
</main>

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
 
 <Header />
 <main>
   <Router />

`````

### Actual (oxfmt)

`````svelte
<script></script>

<style></style>

<Header />
<main>
  <Router />
</main>

`````

### Expected (prettier)

`````svelte
<script>
</script>

<style>
</style>

<Header />
<main>
  <Router />
</main>

`````
