# externals/plugin-svelte-printer/event-handler-comments.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,7 +1,9 @@
 <button
-  on:click={// comment
-  () => {
-    /* another comment */
-    fn();
-  }}
+  on:click={
+    // comment
+    () => {
+      /* another comment */
+      fn();
+    }
+  }
 ></button>

`````

### Actual (oxfmt)

`````svelte
<button
  on:click={
    // comment
    () => {
      /* another comment */
      fn();
    }
  }
></button>

`````

### Expected (prettier)

`````svelte
<button
  on:click={// comment
  () => {
    /* another comment */
    fn();
  }}
></button>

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
@@ -1,7 +1,8 @@
 <button
-  on:click={// comment
-  () => {
-    /* another comment */
-    fn();
-  }}>
-</button>
+  on:click={
+    // comment
+    () => {
+      /* another comment */
+      fn();
+    }
+  }></button>

`````

### Actual (oxfmt)

`````svelte
<button
  on:click={
    // comment
    () => {
      /* another comment */
      fn();
    }
  }></button>

`````

### Expected (prettier)

`````svelte
<button
  on:click={// comment
  () => {
    /* another comment */
    fn();
  }}>
</button>

`````
