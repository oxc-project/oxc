# externals/plugin-svelte-printer/region-markers.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -2,8 +2,8 @@
 <body></body>
 
 <!-- #endregion -->
 
+<!-- #endregion -->
+
 <!-- #region STYLES -->
 <style></style>
-
-<!-- #endregion -->

`````

### Actual (oxfmt)

`````svelte
<!-- #region MARKUP -->
<body></body>

<!-- #endregion -->

<!-- #endregion -->

<!-- #region STYLES -->
<style></style>

`````

### Expected (prettier)

`````svelte
<!-- #region MARKUP -->
<body></body>

<!-- #endregion -->

<!-- #region STYLES -->
<style></style>

<!-- #endregion -->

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
@@ -2,8 +2,8 @@
 
 <!-- #region STYLES -->
 <style></style>
 
-<!-- #endregion -->
-
 <!-- #region MARKUP -->
 <body></body>
+
+<!-- #endregion -->

`````

### Actual (oxfmt)

`````svelte
<!-- #endregion -->

<!-- #region STYLES -->
<style></style>

<!-- #region MARKUP -->
<body></body>

<!-- #endregion -->

`````

### Expected (prettier)

`````svelte
<!-- #endregion -->

<!-- #region STYLES -->
<style></style>

<!-- #endregion -->

<!-- #region MARKUP -->
<body></body>

`````
